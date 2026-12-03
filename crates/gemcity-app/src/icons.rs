use dioxus::prelude::*;

/// Minimal, crisp Lucide-style monochrome SVG icon set (1.6px stroke, `currentColor`).
/// Keeps the entire desktop interface sharp and modern with zero emoji clutter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconKind {
    PanelLeft,
    PanelRight,
    FilePlus,
    FolderPlus,
    Folder,
    FolderOpen,
    FileText,
    AudioLines,
    Search,
    Settings,
    Sun,
    Moon,
    Play,
    Download,
    Cpu,
    ChevronRight,
    ChevronDown,
    ChevronsUpDown,
    ArrowUpDown,
    Trash,
    Pencil,
    Copy,
    FolderInput,
    Mic,
    Sliders,
    X,
    Check,
    Save,
    Tag,
    Upload,
    Pause,
    Square,
    Image,
    AlignLeft,
}

#[component]
pub fn Icon(
    kind: IconKind,
    #[props(default = 15)] size: u32,
    #[props(default = String::new())] class: String,
) -> Element {
    let view_box = "0 0 24 24";
    rsx! {
        svg {
            class: "ui-icon {class}",
            width: "{size}",
            height: "{size}",
            view_box: "{view_box}",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            match kind {
                IconKind::PanelLeft => rsx! {
                    rect { width: "18", height: "18", x: "3", y: "3", rx: "2" }
                    path { d: "M9 3v18" }
                },
                IconKind::PanelRight => rsx! {
                    rect { width: "18", height: "18", x: "3", y: "3", rx: "2" }
                    path { d: "M15 3v18" }
                },
                IconKind::FilePlus => rsx! {
                    path { d: "M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z" }
                    path { d: "M14 2v4a2 2 0 0 0 2 2h4" }
                    path { d: "M9 15h6" }
                    path { d: "M12 18v-6" }
                },
                IconKind::FolderPlus => rsx! {
                    path { d: "M12 10v6" }
                    path { d: "M9 13h6" }
                    path { d: "M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z" }
                },
                IconKind::Folder => rsx! {
                    path { d: "M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z" }
                },
                IconKind::FolderOpen => rsx! {
                    path { d: "m6 14 1.5-2.9A2 2 0 0 1 9.24 10H20a2 2 0 0 1 1.94 2.5l-1.54 6a2 2 0 0 1-1.95 1.5H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H18a2 2 0 0 1 2 2v2" }
                },
                IconKind::FileText => rsx! {
                    path { d: "M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z" }
                    path { d: "M14 2v4a2 2 0 0 0 2 2h4" }
                    path { d: "M10 9H8" }
                    path { d: "M16 13H8" }
                    path { d: "M16 17H8" }
                },
                IconKind::AudioLines => rsx! {
                    path { d: "M2 10v3" }
                    path { d: "M6 6v11" }
                    path { d: "M10 3v18" }
                    path { d: "M14 8v7" }
                    path { d: "M18 5v13" }
                    path { d: "M22 10v3" }
                },
                IconKind::Search => rsx! {
                    circle { cx: "11", cy: "11", r: "8" }
                    path { d: "m21 21-4.3-4.3" }
                },
                IconKind::Settings => rsx! {
                    path { d: "M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z" }
                    circle { cx: "12", cy: "12", r: "3" }
                },
                IconKind::Sun => rsx! {
                    circle { cx: "12", cy: "12", r: "4" }
                    path { d: "M12 2v2" }
                    path { d: "M12 20v2" }
                    path { d: "m4.93 4.93 1.41 1.41" }
                    path { d: "m17.66 17.66 1.41 1.41" }
                    path { d: "M2 12h2" }
                    path { d: "M20 12h2" }
                    path { d: "m6.34 17.66-1.41 1.41" }
                    path { d: "m19.07 4.93-1.41 1.41" }
                },
                IconKind::Moon => rsx! {
                    path { d: "M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z" }
                },
                IconKind::Play => rsx! {
                    polygon { points: "6 3 20 12 6 21 6 3" }
                },
                IconKind::Download => rsx! {
                    path { d: "M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4" }
                    polyline { points: "7 10 12 15 17 10" }
                    line { x1: "12", x2: "12", y1: "15", y2: "3" }
                },
                IconKind::Cpu => rsx! {
                    rect { width: "16", height: "16", x: "4", y: "4", rx: "2" }
                    rect { width: "6", height: "6", x: "9", y: "9", rx: "1" }
                    path { d: "M15 2v2" }
                    path { d: "M15 20v2" }
                    path { d: "M2 15h2" }
                    path { d: "M2 9h2" }
                    path { d: "M20 15h2" }
                    path { d: "M20 9h2" }
                    path { d: "M9 2v2" }
                    path { d: "M9 20v2" }
                },
                IconKind::ChevronRight => rsx! {
                    path { d: "m9 18 6-6-6-6" }
                },
                IconKind::ChevronDown => rsx! {
                    path { d: "m6 9 6 6 6-6" }
                },
                IconKind::ChevronsUpDown => rsx! {
                    path { d: "m7 15 5 5 5-5" }
                    path { d: "m7 9 5-5 5 5" }
                },
                IconKind::ArrowUpDown => rsx! {
                    path { d: "m21 16-4 4-4-4" }
                    path { d: "M17 20V4" }
                    path { d: "m3 8 4-4 4 4" }
                    path { d: "M7 4v16" }
                },
                IconKind::Trash => rsx! {
                    path { d: "M3 6h18" }
                    path { d: "M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6" }
                    path { d: "M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2" }
                },
                IconKind::Pencil => rsx! {
                    path { d: "M21.174 6.812a1 1 0 0 0-3.986-3.987L3.842 16.174a2 2 0 0 0-.5.83l-1.321 4.352a.5.5 0 0 0 .623.622l4.353-1.32a2 2 0 0 0 .83-.497z" }
                },
                IconKind::Copy => rsx! {
                    rect { width: "14", height: "14", x: "8", y: "8", rx: "2", ry: "2" }
                    path { d: "M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2" }
                },
                IconKind::FolderInput => rsx! {
                    path { d: "M2 9V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H20a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2v-1" }
                    path { d: "M2 13h10" }
                    path { d: "m9 16 3-3-3-3" }
                },
                IconKind::Mic => rsx! {
                    path { d: "M12 2a3 3 0 0 0-3 3v7a3 3 0 0 0 6 0V5a3 3 0 0 0-3-3Z" }
                    path { d: "M19 10v2a7 7 0 0 1-14 0v-2" }
                    line { x1: "12", x2: "12", y1: "19", y2: "22" }
                },
                IconKind::Sliders => rsx! {
                    line { x1: "21", x2: "14", y1: "4", y2: "4" }
                    line { x1: "10", x2: "3", y1: "4", y2: "4" }
                    line { x1: "21", x2: "12", y1: "12", y2: "12" }
                    line { x1: "8", x2: "3", y1: "12", y2: "12" }
                    line { x1: "21", x2: "16", y1: "20", y2: "20" }
                    line { x1: "12", x2: "3", y1: "20", y2: "20" }
                },
                IconKind::X => rsx! {
                    path { d: "M18 6 6 18" }
                    path { d: "m6 6 12 12" }
                },
                IconKind::Check => rsx! {
                    path { d: "M20 6 9 17l-5-5" }
                },
                IconKind::Save => rsx! {
                    path { d: "M15.2 3a2 2 0 0 1 1.4.6l3.8 3.8a2 2 0 0 1 .6 1.4V19a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z" }
                    path { d: "M17 21v-7a1 1 0 0 0-1-1H8a1 1 0 0 0-1 1v7" }
                    path { d: "M7 3v4a1 1 0 0 0 1 1h7" }
                },
                IconKind::Tag => rsx! {
                    path { d: "M12.586 2.586A2 2 0 0 0 11.172 2H4a2 2 0 0 0-2 2v7.172a2 2 0 0 0 .586 1.414l8.704 8.704a2.426 2.426 0 0 0 3.42 0l6.58-6.58a2.426 2.426 0 0 0 0-3.42z" }
                    circle { cx: "7.5", cy: "7.5", r: ".5", fill: "currentColor" }
                },
                IconKind::Upload => rsx! {
                    path { d: "M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4" }
                    polyline { points: "17 8 12 3 7 8" }
                    line { x1: "12", x2: "12", y1: "3", y2: "15" }
                },
                IconKind::Pause => rsx! {
                    rect { x: "6", y: "4", width: "4", height: "16", rx: "1" }
                    rect { x: "14", y: "4", width: "4", height: "16", rx: "1" }
                },
                IconKind::Square => rsx! {
                    rect { x: "5", y: "5", width: "14", height: "14", rx: "2" }
                },
                IconKind::Image => rsx! {
                    rect { width: "18", height: "18", x: "3", y: "3", rx: "2", ry: "2" }
                    circle { cx: "9", cy: "9", r: "2" }
                    path { d: "m21 15-3.086-3.086a2 2 0 0 0-2.828 0L6 21" }
                },
                IconKind::AlignLeft => rsx! {
                    line { x1: "21", x2: "3", y1: "6", y2: "6" }
                    line { x1: "15", x2: "3", y1: "12", y2: "12" }
                    line { x1: "17", x2: "3", y1: "18", y2: "18" }
                },
            }
        }
    }
}
