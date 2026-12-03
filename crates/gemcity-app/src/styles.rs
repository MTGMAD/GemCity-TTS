/// Modern studio CSS design system for GemCity-TTS (Dark & Light themes).
pub const APP_CSS: &str = r#"
:root {
    --font-sans: -apple-system, BlinkMacSystemFont, "Inter", "Segoe UI", Roboto, sans-serif;
    --font-mono: "JetBrains Mono", "Fira Code", ui-monospace, SFMono-Regular, Menlo, monospace;

    --bg-app: #0b0e14;
    --bg-panel: #111621;
    --bg-elevated: #171d2b;
    --bg-input: #0e131d;
    --bg-hover: rgba(148, 163, 184, 0.10);
    --bg-active: rgba(124, 108, 255, 0.16);
    --border: rgba(148, 163, 184, 0.14);
    --border-strong: rgba(148, 163, 184, 0.26);

    --text-primary: #eef2ff;
    --text-secondary: #9aa5be;
    --text-muted: #64708a;

    --accent: #7c6cff;
    --accent-hover: #8f82ff;
    --accent-soft: rgba(124, 108, 255, 0.16);
    --success: #22c55e;
    --success-soft: rgba(34, 197, 94, 0.14);
    --warning: #f59e0b;
    --warning-soft: rgba(245, 158, 11, 0.14);
    --danger: #ef4444;
    --danger-soft: rgba(239, 68, 68, 0.14);

    --radius-sm: 6px;
    --radius-md: 10px;
    --radius-lg: 14px;
    --shadow-lg: 0 20px 50px rgba(0, 0, 0, 0.55);
}

.theme-light {
    --bg-app: #f4f6fb;
    --bg-panel: #ffffff;
    --bg-elevated: #f8fafd;
    --bg-input: #ffffff;
    --bg-hover: rgba(15, 23, 42, 0.05);
    --bg-active: rgba(99, 85, 240, 0.12);
    --border: rgba(15, 23, 42, 0.10);
    --border-strong: rgba(15, 23, 42, 0.20);

    --text-primary: #0f172a;
    --text-secondary: #475569;
    --text-muted: #64748b;

    --accent: #6355f0;
    --accent-hover: #5243e2;
    --accent-soft: rgba(99, 85, 240, 0.12);
    --shadow-lg: 0 18px 45px rgba(15, 23, 42, 0.16);
}

* {
    box-sizing: border-box;
}

html, body, #main {
    margin: 0;
    padding: 0;
    width: 100%;
    height: 100%;
    overflow: hidden;
    font-family: var(--font-sans);
    background: var(--bg-app);
    color: var(--text-primary);
    -webkit-font-smoothing: antialiased;
}

.app-shell {
    display: flex;
    flex-direction: column;
    width: 100vw;
    height: 100vh;
    background: var(--bg-app);
    color: var(--text-primary);
}

/* Top Bar */
.top-bar {
    height: 50px;
    padding: 0 14px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    background: var(--bg-panel);
    border-bottom: 1px solid var(--border);
    flex-shrink: 0;
    user-select: none;
}

.top-bar-group {
    display: flex;
    align-items: center;
    gap: 8px;
}

.brand-mark {
    display: flex;
    align-items: center;
    gap: 8px;
    font-weight: 700;
    font-size: 13.5px;
    letter-spacing: -0.01em;
    padding-right: 6px;
}

.brand-dot {
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: linear-gradient(135deg, #7c6cff, #38bdf8);
    box-shadow: 0 0 10px rgba(124, 108, 255, 0.65);
}

.note-breadcrumb {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 13px;
    color: var(--text-secondary);
    max-width: 340px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
}

.note-breadcrumb strong {
    color: var(--text-primary);
    font-weight: 600;
}

.dirty-dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--warning);
    display: inline-block;
}

.segmented {
    display: inline-flex;
    background: var(--bg-input);
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    padding: 2px;
    gap: 2px;
}

.segmented button {
    border: none;
    background: transparent;
    color: var(--text-secondary);
    padding: 4px 10px;
    font-size: 12px;
    font-weight: 500;
    border-radius: 4px;
    cursor: pointer;
    transition: background 0.14s, color 0.14s;
}

.segmented button.active {
    background: var(--accent);
    color: #ffffff;
}

.segmented button:hover:not(.active) {
    background: var(--bg-hover);
    color: var(--text-primary);
}

/* Buttons & Inputs */
.icon-btn, .btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    border: 1px solid var(--border);
    background: var(--bg-elevated);
    color: var(--text-primary);
    border-radius: var(--radius-sm);
    font-size: 12.5px;
    font-weight: 500;
    padding: 6px 10px;
    cursor: pointer;
    transition: all 0.14s ease;
}

.icon-btn:hover, .btn:hover {
    border-color: var(--border-strong);
    background: var(--bg-hover);
}

.icon-btn.active {
    background: var(--accent-soft);
    border-color: rgba(124, 108, 255, 0.45);
    color: var(--accent-hover);
}

.btn-primary {
    background: var(--accent);
    border-color: transparent;
    color: #ffffff;
}

.btn-primary:hover {
    background: var(--accent-hover);
}

.btn-danger {
    background: var(--danger-soft);
    border-color: rgba(239, 68, 68, 0.35);
    color: var(--danger);
}

.btn-sm {
    padding: 4px 8px;
    font-size: 11.5px;
}

.pill {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    padding: 3px 8px;
    border-radius: 999px;
    font-size: 11px;
    font-weight: 600;
    border: 1px solid var(--border);
    background: var(--bg-elevated);
    color: var(--text-secondary);
}

.pill-cpu {
    border-color: rgba(34, 197, 94, 0.35);
    background: var(--success-soft);
    color: var(--success);
}

.pill-accent {
    border-color: rgba(124, 108, 255, 0.35);
    background: var(--accent-soft);
    color: var(--accent-hover);
}

.pill-warn {
    border-color: rgba(245, 158, 11, 0.35);
    background: var(--warning-soft);
    color: var(--warning);
}

.input, .select, .textarea {
    width: 100%;
    background: var(--bg-input);
    color: var(--text-primary);
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    padding: 7px 10px;
    font-family: inherit;
    font-size: 12.5px;
    outline: none;
    transition: border-color 0.14s;
}

.input:focus, .select:focus, .textarea:focus {
    border-color: var(--accent);
}

/* Main 3-Pane Workspace */
.workspace-body {
    flex: 1;
    min-height: 0;
    display: flex;
    overflow: hidden;
}

/* Left Vault Sidebar */
.left-sidebar {
    width: 268px;
    flex-shrink: 0;
    background: var(--bg-panel);
    border-right: 1px solid var(--border);
    display: flex;
    flex-direction: column;
    min-height: 0;
}

.sidebar-header {
    padding: 12px 12px 8px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 6px;
}

.sidebar-title {
    font-size: 11px;
    font-weight: 700;
    text-transform: uppercase;
    letter-spacing: 0.08em;
    color: var(--text-muted);
}

.vault-bar {
    padding: 0 12px 10px;
    display: flex;
    flex-direction: column;
    gap: 8px;
    border-bottom: 1px solid var(--border);
}

.vault-name-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 6px;
}

.vault-name {
    font-size: 13px;
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
}

.vault-actions {
    display: flex;
    gap: 6px;
}

.vault-tree {
    flex: 1;
    overflow-y: auto;
    padding: 8px 6px;
}

.tree-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 6px;
    padding: 6px 8px;
    border-radius: var(--radius-sm);
    font-size: 13px;
    color: var(--text-secondary);
    cursor: pointer;
    user-select: none;
    transition: background 0.12s, color 0.12s;
}

.tree-row:hover {
    background: var(--bg-hover);
    color: var(--text-primary);
}

.tree-row.selected {
    background: var(--bg-active);
    color: var(--text-primary);
    font-weight: 600;
}

.tree-row-main {
    display: flex;
    align-items: center;
    gap: 7px;
    min-width: 0;
    flex: 1;
}

.tree-label {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
}

.tree-row-actions {
    display: none;
    gap: 3px;
}

.tree-row:hover .tree-row-actions {
    display: inline-flex;
}

.mini-action {
    border: none;
    background: transparent;
    color: var(--text-muted);
    cursor: pointer;
    padding: 2px 4px;
    border-radius: 4px;
    font-size: 11px;
}

.mini-action:hover {
    background: var(--bg-hover);
    color: var(--text-primary);
}

.inline-create-box {
    padding: 8px 12px;
    background: var(--bg-elevated);
    border-bottom: 1px solid var(--border);
    display: flex;
    flex-direction: column;
    gap: 6px;
}

/* Center Editor + Preview */
.editor-workspace {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    background: var(--bg-app);
}

.editor-panes {
    flex: 1;
    min-height: 0;
    display: flex;
    overflow: hidden;
}

.editor-column {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    position: relative;
}

.editor-column.with-divider {
    border-right: 1px solid var(--border);
}

.markdown-textarea {
    flex: 1;
    width: 100%;
    resize: none;
    border: none;
    outline: none;
    background: transparent;
    color: var(--text-primary);
    font-family: var(--font-mono);
    font-size: 14px;
    line-height: 1.72;
    padding: 24px 28px;
}

.preview-column {
    flex: 1;
    min-width: 0;
    overflow-y: auto;
    padding: 24px 32px;
    background: var(--bg-app);
}

.markdown-prose {
    max-width: 760px;
    margin: 0 auto;
    font-size: 15px;
    line-height: 1.75;
    color: var(--text-primary);
}

.markdown-prose h1, .markdown-prose h2, .markdown-prose h3 {
    letter-spacing: -0.02em;
    margin-top: 1.4em;
    margin-bottom: 0.5em;
}

.markdown-prose h1 { font-size: 1.85em; border-bottom: 1px solid var(--border); padding-bottom: 0.3em; }
.markdown-prose h2 { font-size: 1.38em; }
.markdown-prose p { margin: 0.8em 0; color: var(--text-primary); }
.markdown-prose code {
    background: var(--bg-elevated);
    border: 1px solid var(--border);
    border-radius: 4px;
    padding: 2px 5px;
    font-family: var(--font-mono);
    font-size: 0.88em;
}
.markdown-prose blockquote {
    border-left: 3px solid var(--accent);
    margin: 1em 0;
    padding: 4px 14px;
    color: var(--text-secondary);
    background: var(--bg-elevated);
    border-radius: 0 var(--radius-sm) var(--radius-sm) 0;
}

/* Inline Audio Player Card inside Markdown Preview */
.inline-player-card {
    max-width: 760px;
    margin: 16px auto;
    padding: 14px 16px;
    border-radius: var(--radius-md);
    background: var(--bg-panel);
    border: 1px solid var(--border-strong);
    display: flex;
    flex-direction: column;
    gap: 10px;
}

.inline-player-top {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
}

.inline-player-title {
    font-weight: 600;
    font-size: 13.5px;
}

.inline-player-path {
    font-size: 11.5px;
    color: var(--text-muted);
    font-family: var(--font-mono);
}

.inline-player-wave {
    height: 30px;
    border-radius: 6px;
    background: linear-gradient(90deg, var(--accent-soft) 0%, rgba(56, 189, 248, 0.14) 100%);
    border: 1px dashed rgba(124, 108, 255, 0.35);
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 11.5px;
    color: var(--text-secondary);
}

.editor-footer {
    height: 32px;
    padding: 0 16px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    font-size: 11.5px;
    color: var(--text-muted);
    background: var(--bg-panel);
    border-top: 1px solid var(--border);
    flex-shrink: 0;
}

.footer-group {
    display: flex;
    align-items: center;
    gap: 14px;
}

/* Right TTS Studio Sidebar */
.right-sidebar {
    width: 316px;
    flex-shrink: 0;
    background: var(--bg-panel);
    border-left: 1px solid var(--border);
    display: flex;
    flex-direction: column;
    min-height: 0;
}

.tts-scroll {
    flex: 1;
    overflow-y: auto;
    padding: 12px;
    display: flex;
    flex-direction: column;
    gap: 14px;
}

.studio-card {
    background: var(--bg-elevated);
    border: 1px solid var(--border);
    border-radius: var(--radius-md);
    padding: 12px;
    display: flex;
    flex-direction: column;
    gap: 10px;
}

.studio-label {
    font-size: 11px;
    font-weight: 700;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--text-muted);
    display: flex;
    align-items: center;
    justify-content: space-between;
}

.field-group {
    display: flex;
    flex-direction: column;
    gap: 5px;
}

.field-label {
    font-size: 12px;
    color: var(--text-secondary);
    display: flex;
    justify-content: space-between;
}

.chip-row {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
}

.tag-chip {
    border: 1px solid rgba(124, 108, 255, 0.35);
    background: var(--accent-soft);
    color: var(--accent-hover);
    border-radius: 999px;
    padding: 3px 9px;
    font-family: var(--font-mono);
    font-size: 11.5px;
    cursor: pointer;
}

.tag-chip:hover {
    background: var(--accent);
    color: #ffffff;
}

.caveat-note {
    font-size: 11.5px;
    line-height: 1.45;
    color: var(--text-secondary);
    background: var(--warning-soft);
    border: 1px solid rgba(245, 158, 11, 0.25);
    border-radius: var(--radius-sm);
    padding: 8px 10px;
}

/* Floating Right-Click Context Menu */
.context-backdrop {
    position: fixed;
    inset: 0;
    z-index: 900;
}

.context-menu {
    position: fixed;
    z-index: 901;
    min-width: 245px;
    background: var(--bg-panel);
    border: 1px solid var(--border-strong);
    border-radius: var(--radius-md);
    box-shadow: var(--shadow-lg);
    padding: 6px;
    display: flex;
    flex-direction: column;
    gap: 2px;
}

.context-item {
    border: none;
    background: transparent;
    color: var(--text-primary);
    text-align: left;
    padding: 8px 10px;
    border-radius: var(--radius-sm);
    font-size: 12.5px;
    cursor: pointer;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
}

.context-item:hover {
    background: var(--accent-soft);
    color: var(--accent-hover);
}

.context-divider {
    height: 1px;
    background: var(--border);
    margin: 4px 6px;
}

.context-section-title {
    font-size: 10.5px;
    font-weight: 700;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--text-muted);
    padding: 4px 10px 2px;
}

/* Modals (Settings & MP3 Tag Editor) */
.modal-overlay {
    position: fixed;
    inset: 0;
    z-index: 1000;
    background: rgba(5, 8, 15, 0.72);
    backdrop-filter: blur(6px);
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 20px;
}

.modal-window {
    width: min(860px, 94vw);
    max-height: 86vh;
    background: var(--bg-panel);
    border: 1px solid var(--border-strong);
    border-radius: var(--radius-lg);
    box-shadow: var(--shadow-lg);
    display: flex;
    flex-direction: column;
    overflow: hidden;
}

.modal-header {
    padding: 16px 20px;
    border-bottom: 1px solid var(--border);
    display: flex;
    align-items: center;
    justify-content: space-between;
}

.modal-header h2 {
    margin: 0;
    font-size: 16px;
    font-weight: 700;
}

.modal-tabs {
    display: flex;
    gap: 4px;
    padding: 10px 20px 0;
    border-bottom: 1px solid var(--border);
}

.modal-tab {
    border: none;
    background: transparent;
    color: var(--text-secondary);
    padding: 8px 14px;
    font-size: 13px;
    font-weight: 600;
    border-bottom: 2px solid transparent;
    cursor: pointer;
}

.modal-tab.active {
    color: var(--accent-hover);
    border-bottom-color: var(--accent);
}

.modal-body {
    flex: 1;
    overflow-y: auto;
    padding: 18px 20px;
    display: flex;
    flex-direction: column;
    gap: 14px;
}

.modal-footer {
    padding: 14px 20px;
    border-top: 1px solid var(--border);
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
}

.engine-card {
    background: var(--bg-elevated);
    border: 1px solid var(--border);
    border-radius: var(--radius-md);
    padding: 14px 16px;
    display: flex;
    flex-direction: column;
    gap: 10px;
}

.engine-card-top {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 12px;
}

.engine-meta-grid {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
}

.form-grid-2 {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 12px;
}

/* Status Toast */
.toast-banner {
    position: fixed;
    bottom: 42px;
    right: 20px;
    z-index: 1200;
    background: var(--bg-panel);
    border: 1px solid var(--accent);
    color: var(--text-primary);
    padding: 10px 14px;
    border-radius: var(--radius-md);
    box-shadow: var(--shadow-lg);
    font-size: 12.5px;
    display: flex;
    align-items: center;
    gap: 10px;
    max-width: 440px;
}

/* Scrollbars */
::-webkit-scrollbar {
    width: 8px;
    height: 8px;
}
::-webkit-scrollbar-track {
    background: transparent;
}
::-webkit-scrollbar-thumb {
    background: rgba(148, 163, 184, 0.22);
    border-radius: 4px;
}
::-webkit-scrollbar-thumb:hover {
    background: rgba(148, 163, 184, 0.38);
}
"#;
