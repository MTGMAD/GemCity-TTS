use rodio::buffer::SamplesBuffer;
use rodio::{Decoder, DeviceSinkBuilder, Player, Source};
use std::fs::File;
use std::io::BufReader;
use std::num::NonZero;
use std::path::PathBuf;
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use crate::error::{AudioError, Result};
use crate::tags::PcmAudio;

/// Snapshot of current playback state polled safely by the UI thread.
#[derive(Debug, Clone, PartialEq)]
pub struct PlaybackSnapshot {
    pub active_path: Option<PathBuf>,
    pub active_label: Option<String>,
    pub is_playing: bool,
    pub is_paused: bool,
    pub position_secs: f32,
    pub duration_secs: f32,
    pub speed: f32,
    pub volume: f32,
    pub last_error: Option<String>,
}

impl Default for PlaybackSnapshot {
    fn default() -> Self {
        Self {
            active_path: None,
            active_label: None,
            is_playing: false,
            is_paused: false,
            position_secs: 0.0,
            duration_secs: 0.0,
            speed: 1.0,
            volume: 1.0,
            last_error: None,
        }
    }
}

enum PlayerCmd {
    PlayFile {
        path: PathBuf,
        label: String,
        speed: f32,
        known_duration: Option<f32>,
    },
    PlayPcm {
        audio: PcmAudio,
        label: String,
    },
    TogglePause,
    Stop,
    Seek(f32),
    SetSpeed(f32),
    SetVolume(f32),
}

/// Thread-safe handle to a dedicated local `rodio` playback worker thread.
///
/// Opens the OS audio output device lazily on first playback so headless tests
/// and systems without an audio device never crash on app startup.
#[derive(Clone)]
pub struct AudioPlayerHandle {
    tx: Sender<PlayerCmd>,
    state: Arc<Mutex<PlaybackSnapshot>>,
}

impl std::fmt::Debug for AudioPlayerHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AudioPlayerHandle")
            .field("snapshot", &self.snapshot())
            .finish()
    }
}

impl Default for AudioPlayerHandle {
    fn default() -> Self {
        Self::new()
    }
}

impl AudioPlayerHandle {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel::<PlayerCmd>();
        let state = Arc::new(Mutex::new(PlaybackSnapshot::default()));
        let state_bg = Arc::clone(&state);

        let _ = thread::Builder::new()
            .name("gemcity-audio-player".to_string())
            .spawn(move || run_audio_loop(&rx, &state_bg));

        Self { tx, state }
    }

    pub fn snapshot(&self) -> PlaybackSnapshot {
        self.state
            .lock()
            .map_or_else(|_| PlaybackSnapshot::default(), |g| g.clone())
    }

    pub fn play_file(
        &self,
        path: PathBuf,
        label: impl Into<String>,
        speed: f32,
        known_duration: Option<f32>,
    ) -> Result<()> {
        self.tx
            .send(PlayerCmd::PlayFile {
                path,
                label: label.into(),
                speed,
                known_duration,
            })
            .map_err(|_| AudioError::Playback("audio worker thread stopped".into()))
    }

    pub fn play_pcm(&self, audio: PcmAudio, label: impl Into<String>) -> Result<()> {
        self.tx
            .send(PlayerCmd::PlayPcm {
                audio,
                label: label.into(),
            })
            .map_err(|_| AudioError::Playback("audio worker thread stopped".into()))
    }

    pub fn toggle_pause(&self) {
        let _ = self.tx.send(PlayerCmd::TogglePause);
    }

    pub fn stop(&self) {
        let _ = self.tx.send(PlayerCmd::Stop);
    }

    pub fn seek(&self, secs: f32) {
        let _ = self.tx.send(PlayerCmd::Seek(secs.max(0.0)));
    }

    pub fn set_speed(&self, speed: f32) {
        let _ = self.tx.send(PlayerCmd::SetSpeed(speed.clamp(0.5, 2.0)));
    }

    pub fn set_volume(&self, volume: f32) {
        let _ = self.tx.send(PlayerCmd::SetVolume(volume.clamp(0.0, 1.5)));
    }
}

fn run_audio_loop(rx: &mpsc::Receiver<PlayerCmd>, shared: &Arc<Mutex<PlaybackSnapshot>>) {
    let mut output_sink = None;
    let mut active_player: Option<Player> = None;
    let mut current_volume = 1.0_f32;

    loop {
        // Poll every 80ms while playing so position updates smoothly
        let cmd = match rx.recv_timeout(Duration::from_millis(80)) {
            Ok(c) => Some(c),
            Err(mpsc::RecvTimeoutError::Timeout) => None,
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        };

        if let Some(cmd) = cmd {
            match cmd {
                PlayerCmd::PlayFile {
                    path,
                    label,
                    speed,
                    known_duration,
                } => {
                    if output_sink.is_none() {
                        match DeviceSinkBuilder::open_default_sink() {
                            Ok(sink) => output_sink = Some(sink),
                            Err(err) => {
                                set_error(shared, format!("No audio output device: {err}"));
                                continue;
                            }
                        }
                    }

                    if let Some(ref p) = active_player {
                        p.stop();
                    }
                    active_player = None;

                    let file = match File::open(&path) {
                        Ok(f) => f,
                        Err(err) => {
                            set_error(shared, format!("Cannot open {}: {err}", path.display()));
                            continue;
                        }
                    };
                    let decoder = match Decoder::try_from(BufReader::new(file)) {
                        Ok(d) => d,
                        Err(err) => {
                            set_error(shared, format!("Cannot decode {}: {err}", path.display()));
                            continue;
                        }
                    };

                    let duration = known_duration
                        .or_else(|| decoder.total_duration().map(|d| d.as_secs_f32()))
                        .unwrap_or(0.0);

                    if let Some(ref sink) = output_sink {
                        let player = Player::connect_new(sink.mixer());
                        let clamped_speed = speed.clamp(0.5, 2.0);
                        player.set_speed(clamped_speed);
                        player.set_volume(current_volume);
                        player.append(decoder);
                        player.play();
                        active_player = Some(player);

                        if let Ok(mut g) = shared.lock() {
                            g.active_path = Some(path);
                            g.active_label = Some(label);
                            g.is_playing = true;
                            g.is_paused = false;
                            g.position_secs = 0.0;
                            g.duration_secs = duration;
                            g.speed = clamped_speed;
                            g.volume = current_volume;
                            g.last_error = None;
                        }
                    }
                }

                PlayerCmd::PlayPcm { audio, label } => {
                    if output_sink.is_none() {
                        match DeviceSinkBuilder::open_default_sink() {
                            Ok(sink) => output_sink = Some(sink),
                            Err(err) => {
                                set_error(shared, format!("No audio output device: {err}"));
                                continue;
                            }
                        }
                    }

                    if let Some(ref p) = active_player {
                        p.stop();
                    }
                    active_player = None;

                    let duration = audio.duration_secs();
                    let Some(channels) = NonZero::new(audio.channels) else {
                        continue;
                    };
                    let Some(sample_rate) = NonZero::new(audio.sample_rate) else {
                        continue;
                    };
                    let source = SamplesBuffer::new(channels, sample_rate, audio.samples);

                    if let Some(ref sink) = output_sink {
                        let player = Player::connect_new(sink.mixer());
                        player.set_speed(1.0);
                        player.set_volume(current_volume);
                        player.append(source);
                        player.play();
                        active_player = Some(player);

                        if let Ok(mut g) = shared.lock() {
                            g.active_path = None;
                            g.active_label = Some(label);
                            g.is_playing = true;
                            g.is_paused = false;
                            g.position_secs = 0.0;
                            g.duration_secs = duration;
                            g.speed = 1.0;
                            g.volume = current_volume;
                            g.last_error = None;
                        }
                    }
                }

                PlayerCmd::TogglePause => {
                    if let Some(ref p) = active_player {
                        if p.is_paused() {
                            p.play();
                        } else {
                            p.pause();
                        }
                        if let Ok(mut g) = shared.lock() {
                            g.is_paused = p.is_paused();
                            g.is_playing = !p.is_paused() && !p.empty();
                        }
                    }
                }

                PlayerCmd::Stop => {
                    if let Some(ref p) = active_player {
                        p.stop();
                    }
                    active_player = None;
                    if let Ok(mut g) = shared.lock() {
                        g.is_playing = false;
                        g.is_paused = false;
                        g.position_secs = 0.0;
                    }
                }

                PlayerCmd::Seek(secs) => {
                    if let Some(ref p) = active_player {
                        if let Err(err) = p.try_seek(Duration::from_secs_f32(secs)) {
                            tracing::debug!("seek failed: {err:?}");
                        } else if let Ok(mut g) = shared.lock() {
                            g.position_secs = secs;
                        }
                    }
                }

                PlayerCmd::SetSpeed(speed) => {
                    if let Some(ref p) = active_player {
                        p.set_speed(speed);
                    }
                    if let Ok(mut g) = shared.lock() {
                        g.speed = speed;
                    }
                }

                PlayerCmd::SetVolume(vol) => {
                    current_volume = vol;
                    if let Some(ref p) = active_player {
                        p.set_volume(vol);
                    }
                    if let Ok(mut g) = shared.lock() {
                        g.volume = vol;
                    }
                }
            }
        }

        // Update live playhead position & detect track completion
        if let Some(ref p) = active_player {
            let empty = p.empty();
            let paused = p.is_paused();
            let pos = p.get_pos().as_secs_f32();
            if let Ok(mut g) = shared.lock() {
                if empty {
                    g.is_playing = false;
                    g.is_paused = false;
                    g.position_secs = 0.0;
                } else {
                    g.is_playing = !paused;
                    g.is_paused = paused;
                    g.position_secs = pos;
                }
            }
            if empty {
                active_player = None;
            }
        }
    }
}

fn set_error(shared: &Arc<Mutex<PlaybackSnapshot>>, msg: String) {
    tracing::warn!("{msg}");
    if let Ok(mut g) = shared.lock() {
        g.is_playing = false;
        g.is_paused = false;
        g.last_error = Some(msg);
    }
}
