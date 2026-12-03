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
use crate::state::{AppState, ResizeSide, SidebarResizeDrag, VaultDropTarget};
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
    let active_drag = state
        .vault_drag
        .read()
        .clone()
        .filter(|d| d.active);
    let active_drop = state.vault_drop_target.read().clone();

    let theme_class = match settings.theme {
        ThemeMode::Dark => "theme-dark",
        ThemeMode::Light => "theme-light",
    };
    let mut shell_class = format!("app-shell {theme_class}");
    if resizing.is_some() {
        shell_class.push_str(" is-resizing");
    } else if active_drag.is_some() {
        shell_class.push_str(" is-dragging");
    }

    rsx! {
        style { "{APP_CSS}" }
        div {
            class: "{shell_class}",
            onmousemove: move |evt| {
                let coords = evt.client_coordinates();
                let resize_opt = *state.resizing_sidebar.read();
                if let Some(drag) = resize_opt {
                    let delta = coords.x - drag.start_x;
                    let mut s = state.settings.write();
                    match drag.side {
                        ResizeSide::Left => {
                            s.left_sidebar_width_px = (drag.start_width + delta).clamp(180.0, 560.0);
                        }
                        ResizeSide::Right => {
                            s.right_sidebar_width_px = (drag.start_width - delta).clamp(240.0, 560.0);
                        }
                    }
                    return;
                }

                let mut drag_guard = state.vault_drag.write();
                if let Some(ref mut drag) = *drag_guard {
                    drag.cur_x = coords.x;
                    drag.cur_y = coords.y;
                    if !drag.active
                        && (coords.x - drag.start_x).hypot(coords.y - drag.start_y) > 5.0
                    {
                        drag.active = true;
                    }
                }
            },
            onmouseup: move |_| {
                if state.resizing_sidebar.read().is_some() {
                    state.resizing_sidebar.set(None);
                    state.persist_settings();
                }

                let finished_drag = state.vault_drag.read().clone();
                let drop_target = state.vault_drop_target.read().clone();
                if finished_drag.is_some() {
                    state.vault_drag.set(None);
                    state.vault_drop_target.set(None);
                    if let Some(drag) = finished_drag
                        && drag.active
                    {
                        state.suppress_next_click.set(true);
                        match drop_target {
                            Some(VaultDropTarget::Folder(dir)) => {
                                state.move_entry(&drag.source_rel, Some(&dir));
                            }
                            Some(VaultDropTarget::Root) => {
                                state.move_entry(&drag.source_rel, None);
                            }
                            None => {}
                        }
                    }
                }
            },
            onmouseleave: move |_| {
                if state.resizing_sidebar.read().is_some() {
                    state.resizing_sidebar.set(None);
                    state.persist_settings();
                }
                if state.vault_drag.read().is_some() {
                    state.vault_drag.set(None);
                    state.vault_drop_target.set(None);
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

            if let Some(drag) = active_drag {
                div {
                    class: "drag-ghost-pill",
                    style: "left: {drag.cur_x + 14.0}px; top: {drag.cur_y + 12.0}px;",
                    Icon { kind: IconKind::FileText, size: 13 }
                    span { "{drag.label}" }
                    match active_drop {
                        Some(VaultDropTarget::Folder(ref dir)) => rsx! {
                            span { class: "drag-ghost-dest", "→ {dir}" }
                        },
                        Some(VaultDropTarget::Root) => rsx! {
                            span { class: "drag-ghost-dest", "→ Vault Root" }
                        },
                        None => rsx! {},
                    }
                }
            }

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
