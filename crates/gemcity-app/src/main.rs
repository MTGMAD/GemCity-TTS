mod components;
mod icons;
mod state;
mod styles;

use dioxus::desktop::{Config, LogicalSize, WindowBuilder};
use dioxus::prelude::*;
use gemcity_core::ThemeMode;
use tracing_subscriber::EnvFilter;

use crate::components::context_menu::{DeleteConfirmModal, EditorContextMenu, VaultContextMenu};
use crate::components::editor_pane::{EditorPane, StatusBar, TransportBar};
use crate::components::mp3_tag_modal::Mp3TagModal;
use crate::components::settings_modal::SettingsModal;
use crate::components::top_bar::TopBar;
use crate::components::tts_sidebar::TtsSidebar;
use crate::components::vault_sidebar::VaultSidebar;
use crate::icons::{Icon, IconKind};
use crate::state::AppState;
use crate::styles::APP_CSS;

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let window = WindowBuilder::new()
        .with_title("GemCity-TTS")
        .with_inner_size(LogicalSize::new(1380.0, 860.0))
        .with_min_inner_size(LogicalSize::new(920.0, 600.0));

    let cfg = Config::new().with_window(window).with_menu(None);
    dioxus::LaunchBuilder::desktop().with_cfg(cfg).launch(App);
}

#[component]
fn App() -> Element {
    let mut state = use_context_provider(AppState::init);

    // Lightweight playback poll task — updates UI playhead smoothly when audio is active
    use_future(move || async move {
        loop {
            tokio::time::sleep(std::time::Duration::from_millis(120)).await;
            let snap = state.audio_player.read().snapshot();
            if *state.playback.read() != snap {
                if let Some(ref err) = snap.last_error {
                    state.notify(err.clone());
                }
                state.playback.set(snap);
            }
        }
    });

    let settings = state.settings.read().clone();
    let toast = state.toast_message.read().clone();

    let shell_class = match settings.theme {
        ThemeMode::Dark => "app-shell theme-dark",
        ThemeMode::Light => "app-shell theme-light",
    };

    rsx! {
        style { "{APP_CSS}" }
        div { class: "{shell_class}",
            TopBar {}

            main { class: "workspace-body",
                if settings.left_sidebar_open {
                    VaultSidebar {}
                }
                EditorPane {}
                if settings.right_sidebar_open {
                    TtsSidebar {}
                }
            }

            TransportBar {}
            StatusBar {}

            EditorContextMenu {}
            VaultContextMenu {}
            DeleteConfirmModal {}
            Mp3TagModal {}
            SettingsModal {}

            if let Some(msg) = toast {
                div { class: "toast-banner",
                    span { "{msg}" }
                    button {
                        class: "ghost-icon-btn",
                        style: "width: 22px; height: 22px;",
                        onclick: move |_| state.toast_message.set(None),
                        Icon { kind: IconKind::X, size: 12 }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn app_renders_without_panicking() {
        let mut dom = VirtualDom::new(App);
        dom.rebuild_in_place();
    }
}
