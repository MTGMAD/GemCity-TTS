mod components;
mod icons;
mod state;
mod styles;

use dioxus::desktop::{Config, LogicalSize, WindowBuilder};
use dioxus::prelude::*;
use gemcity_core::ThemeMode;
use tracing_subscriber::EnvFilter;

use crate::components::context_menu::{DeleteConfirmModal, EditorContextMenu, VaultContextMenu};
use crate::components::editor_pane::{EditorPane, StatusBar};
use crate::components::mp3_tag_modal::Mp3TagModal;
use crate::components::settings_modal::SettingsModal;
use crate::components::top_bar::TopBar;
use crate::components::tts_sidebar::TtsSidebar;
use crate::components::vault_sidebar::VaultSidebar;
use crate::icons::{Icon, IconKind};
use crate::state::{AppState, ResizeSide, SidebarResizeDrag};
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
    let resizing = *state.resizing_sidebar.read();

    let theme_class = match settings.theme {
        ThemeMode::Dark => "theme-dark",
        ThemeMode::Light => "theme-light",
    };
    let shell_class = if resizing.is_some() {
        format!("app-shell {theme_class} is-resizing")
    } else {
        format!("app-shell {theme_class}")
    };

    rsx! {
        style { "{APP_CSS}" }
        div {
            class: "{shell_class}",
            onmousemove: move |evt| {
                let drag_opt = *state.resizing_sidebar.read();
                if let Some(drag) = drag_opt {
                    let cur_x = evt.client_coordinates().x;
                    let delta = cur_x - drag.start_x;
                    let mut s = state.settings.write();
                    match drag.side {
                        ResizeSide::Left => {
                            s.left_sidebar_width_px = (drag.start_width + delta).clamp(180.0, 560.0);
                        }
                        ResizeSide::Right => {
                            s.right_sidebar_width_px = (drag.start_width - delta).clamp(240.0, 560.0);
                        }
                    }
                }
            },
            onmouseup: move |_| {
                if state.resizing_sidebar.read().is_some() {
                    state.resizing_sidebar.set(None);
                    state.persist_settings();
                }
            },
            onmouseleave: move |_| {
                if state.resizing_sidebar.read().is_some() {
                    state.resizing_sidebar.set(None);
                    state.persist_settings();
                }
            },

            TopBar {}

            main { class: "workspace-body",
                if settings.left_sidebar_open {
                    VaultSidebar {}
                    div {
                        class: if resizing.is_some_and(|r| r.side == ResizeSide::Left) {
                            "sidebar-resizer active"
                        } else {
                            "sidebar-resizer"
                        },
                        title: "Drag to resize Vault sidebar (double-click to reset)",
                        onmousedown: move |evt| {
                            evt.prevent_default();
                            let start_width = state.settings.read().left_sidebar_width_px;
                            state.resizing_sidebar.set(Some(SidebarResizeDrag {
                                side: ResizeSide::Left,
                                start_x: evt.client_coordinates().x,
                                start_width,
                            }));
                        },
                        ondoubleclick: move |_| {
                            state.settings.write().left_sidebar_width_px = 256.0;
                            state.persist_settings();
                        },
                    }
                }

                EditorPane {}

                if settings.right_sidebar_open {
                    div {
                        class: if resizing.is_some_and(|r| r.side == ResizeSide::Right) {
                            "sidebar-resizer active"
                        } else {
                            "sidebar-resizer"
                        },
                        title: "Drag to resize TTS Studio sidebar (double-click to reset)",
                        onmousedown: move |evt| {
                            evt.prevent_default();
                            let start_width = state.settings.read().right_sidebar_width_px;
                            state.resizing_sidebar.set(Some(SidebarResizeDrag {
                                side: ResizeSide::Right,
                                start_x: evt.client_coordinates().x,
                                start_width,
                            }));
                        },
                        ondoubleclick: move |_| {
                            state.settings.write().right_sidebar_width_px = 300.0;
                            state.persist_settings();
                        },
                    }
                    TtsSidebar {}
                }
            }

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
