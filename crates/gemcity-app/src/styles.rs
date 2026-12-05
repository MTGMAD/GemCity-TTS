/// Obsidian / Linear / Zed-inspired studio design system for GemCity-TTS.
/// Neutral zinc surfaces, sharp 1px borders, crisp typography, monochrome SVG icons.
pub const APP_CSS: &str = r#"
:root {
    --font-sans: "Inter", -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
    --font-mono: "JetBrains Mono", "Fira Code", ui-monospace, SFMono-Regular, Menlo, monospace;

    --bg-canvas: #111214;
    --bg-sidebar: #16171a;
    --bg-elevated: #1c1e22;
    --bg-surface: #21242a;
    --bg-input: #121316;
    --bg-hover: rgba(255, 255, 255, 0.055);
    --bg-active: rgba(139, 124, 255, 0.14);
    --bg-drop: rgba(139, 124, 255, 0.20);

    --border: rgba(255, 255, 255, 0.075);
    --border-strong: rgba(255, 255, 255, 0.14);
    --guide-line: rgba(255, 255, 255, 0.065);

    --text-primary: #eceef2;
    --text-secondary: #9a9fa8;
    --text-muted: #636873;

    --accent: #8b7cff;
    --accent-hover: #9f93ff;
    --accent-soft: rgba(139, 124, 255, 0.13);
    --accent-border: rgba(139, 124, 255, 0.38);

    --success: #34d399;
    --success-soft: rgba(52, 211, 153, 0.12);
    --warning: #fbbf24;
    --warning-soft: rgba(251, 191, 36, 0.10);
    --danger: #f87171;
    --danger-soft: rgba(248, 113, 113, 0.12);

    --radius-xs: 4px;
    --radius-sm: 6px;
    --radius-md: 8px;
    --radius-lg: 12px;
    --shadow-menu: 0 12px 32px rgba(0, 0, 0, 0.55), 0 0 0 1px rgba(255, 255, 255, 0.08);
    --shadow-modal: 0 24px 64px rgba(0, 0, 0, 0.65), 0 0 0 1px rgba(255, 255, 255, 0.09);
}

.theme-light {
    --bg-canvas: #ffffff;
    --bg-sidebar: #f6f7f9;
    --bg-elevated: #f1f3f6;
    --bg-surface: #e8ebf0;
    --bg-input: #ffffff;
    --bg-hover: rgba(15, 23, 42, 0.05);
    --bg-active: rgba(108, 92, 231, 0.10);
    --bg-drop: rgba(108, 92, 231, 0.16);

    --border: rgba(15, 23, 42, 0.08);
    --border-strong: rgba(15, 23, 42, 0.16);
    --guide-line: rgba(15, 23, 42, 0.08);

    --text-primary: #14161a;
    --text-secondary: #525866;
    --text-muted: #868e9c;

    --accent: #6c5ce7;
    --accent-hover: #5b4bd6;
    --accent-soft: rgba(108, 92, 231, 0.10);
    --accent-border: rgba(108, 92, 231, 0.34);

    --success: #059669;
    --success-soft: rgba(5, 150, 105, 0.10);
    --warning: #d97706;
    --warning-soft: rgba(217, 119, 6, 0.09);
    --danger: #dc2626;
    --danger-soft: rgba(220, 38, 38, 0.10);

    --shadow-menu: 0 10px 30px rgba(15, 23, 42, 0.14), 0 0 0 1px rgba(15, 23, 42, 0.08);
    --shadow-modal: 0 24px 60px rgba(15, 23, 42, 0.18), 0 0 0 1px rgba(15, 23, 42, 0.08);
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
    font-size: 13px;
    background: var(--bg-canvas);
    color: var(--text-primary);
    -webkit-font-smoothing: antialiased;
}

.ui-icon {
    flex-shrink: 0;
    display: inline-block;
    vertical-align: middle;
}

.app-shell {
    display: flex;
    flex-direction: column;
    width: 100vw;
    height: 100vh;
    background: var(--bg-canvas);
    color: var(--text-primary);
}

.app-shell.is-resizing {
    user-select: none;
    cursor: col-resize;
}

.app-shell.is-dragging {
    user-select: none;
    cursor: grabbing;
}

.tree-row.dragging-source {
    opacity: 0.42;
}

.drag-ghost-pill {
    position: fixed;
    z-index: 1500;
    pointer-events: none;
    display: inline-flex;
    align-items: center;
    gap: 7px;
    padding: 5px 10px;
    border-radius: var(--radius-sm);
    background: var(--bg-elevated);
    border: 1px solid var(--accent);
    color: var(--text-primary);
    font-size: 12px;
    font-weight: 500;
    box-shadow: var(--shadow-menu);
    white-space: nowrap;
}

.drag-ghost-dest {
    color: var(--accent-hover);
    font-size: 11px;
}

.sidebar-resizer {
    width: 5px;
    flex-shrink: 0;
    cursor: col-resize;
    background: transparent;
    position: relative;
    z-index: 10;
    margin: 0 -2px;
    transition: background 0.14s ease;
}

.sidebar-resizer::after {
    content: "";
    position: absolute;
    top: 0;
    bottom: 0;
    left: 2px;
    width: 1px;
    background: transparent;
    transition: background 0.14s ease, width 0.14s ease, left 0.14s ease;
}

.sidebar-resizer:hover::after,
.sidebar-resizer.active::after {
    left: 1px;
    width: 3px;
    background: var(--accent);
}

/* Top Bar — Compact 40px studio chrome */
.top-bar {
    height: 40px;
    padding: 0 10px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    background: var(--bg-sidebar);
    border-bottom: 1px solid var(--border);
    flex-shrink: 0;
    user-select: none;
}

.top-bar-group {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
}

.brand-mark {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    font-weight: 600;
    font-size: 12.5px;
    letter-spacing: -0.01em;
    color: var(--text-primary);
    padding: 0 6px 0 4px;
}

.brand-dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--accent);
}

.topbar-sep {
    width: 1px;
    height: 16px;
    background: var(--border-strong);
    margin: 0 2px;
}

.note-breadcrumb {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 12.5px;
    color: var(--text-muted);
    max-width: 360px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
}

.note-breadcrumb strong {
    color: var(--text-primary);
    font-weight: 500;
}

.dirty-dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--warning);
    flex-shrink: 0;
}

/* Segmented View Switcher */
.segmented {
    display: inline-flex;
    background: var(--bg-input);
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    padding: 2px;
    gap: 1px;
}

.segmented button {
    border: none;
    background: transparent;
    color: var(--text-secondary);
    padding: 3px 9px;
    font-size: 11.5px;
    font-weight: 500;
    border-radius: var(--radius-xs);
    cursor: pointer;
    transition: background 0.12s, color 0.12s;
}

.segmented button.active {
    background: var(--bg-surface);
    color: var(--text-primary);
}

.segmented button:hover:not(.active) {
    color: var(--text-primary);
}

/* Refined Buttons */
.ghost-icon-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 28px;
    height: 28px;
    border: none;
    background: transparent;
    color: var(--text-secondary);
    border-radius: var(--radius-sm);
    cursor: pointer;
    transition: background 0.12s, color 0.12s;
}

.ghost-icon-btn:hover {
    background: var(--bg-hover);
    color: var(--text-primary);
}

.ghost-icon-btn.active {
    background: var(--bg-hover);
    color: var(--text-primary);
}

.btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    border: 1px solid var(--border-strong);
    background: var(--bg-elevated);
    color: var(--text-primary);
    border-radius: var(--radius-sm);
    font-family: inherit;
    font-size: 12px;
    font-weight: 500;
    padding: 6px 11px;
    cursor: pointer;
    transition: background 0.12s, border-color 0.12s, color 0.12s;
}

.btn:hover {
    background: var(--bg-surface);
    border-color: var(--border-strong);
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
    background: var(--danger);
    border-color: transparent;
    color: #ffffff;
}

.btn-danger:hover {
    filter: brightness(1.08);
}

.btn-sm {
    padding: 4px 8px;
    font-size: 11.5px;
}

.btn-ghost {
    border-color: transparent;
    background: transparent;
    color: var(--text-secondary);
}

.btn-ghost:hover {
    background: var(--bg-hover);
    color: var(--text-primary);
}

/* Subtle Badges (sparingly used) */
.badge {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 2px 7px;
    border-radius: var(--radius-xs);
    font-size: 11px;
    font-weight: 500;
    border: 1px solid var(--border);
    background: var(--bg-elevated);
    color: var(--text-secondary);
}

.badge-cpu {
    border-color: rgba(52, 211, 153, 0.25);
    background: var(--success-soft);
    color: var(--success);
}

.badge-accent {
    border-color: var(--accent-border);
    background: var(--accent-soft);
    color: var(--accent-hover);
}

.badge-warn {
    border-color: rgba(251, 191, 36, 0.25);
    background: var(--warning-soft);
    color: var(--warning);
}

/* Form Controls */
.input, .select, .textarea {
    width: 100%;
    background: var(--bg-input);
    color: var(--text-primary);
    border: 1px solid var(--border-strong);
    border-radius: var(--radius-sm);
    padding: 6px 9px;
    font-family: inherit;
    font-size: 12.5px;
    outline: none;
    transition: border-color 0.12s;
}

.input:focus, .select:focus, .textarea:focus {
    border-color: var(--accent);
}

input[type="range"] {
    width: 100%;
    accent-color: var(--accent);
    cursor: pointer;
}

/* Main 3-Pane Workspace */
.workspace-body {
    flex: 1;
    min-height: 0;
    display: flex;
    overflow: hidden;
}

/* Left Vault Sidebar — Obsidian-style Explorer */
.left-sidebar {
    width: 256px;
    flex-shrink: 0;
    background: var(--bg-sidebar);
    border-right: 1px solid var(--border);
    display: flex;
    flex-direction: column;
    min-height: 0;
    user-select: none;
}

.vault-toolbar {
    height: 36px;
    padding: 0 8px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    border-bottom: 1px solid var(--border);
    flex-shrink: 0;
}

.vault-toolbar-actions {
    display: flex;
    align-items: center;
    gap: 2px;
}

.vault-search-bar {
    padding: 6px 8px;
    border-bottom: 1px solid var(--border);
    position: relative;
}

.vault-search-bar .input {
    padding: 5px 8px;
    font-size: 12px;
}

.vault-tree {
    flex: 1;
    overflow-y: auto;
    padding: 6px 6px 24px;
}

.vault-tree.drop-root-active {
    background: var(--bg-drop);
    outline: 1px dashed var(--accent);
    outline-offset: -4px;
}

.tree-children-group {
    position: relative;
}

.tree-row {
    display: flex;
    align-items: center;
    gap: 5px;
    height: 27px;
    padding: 0 8px;
    border-radius: var(--radius-xs);
    font-size: 12.5px;
    color: var(--text-secondary);
    cursor: pointer;
    position: relative;
    transition: background 0.1s, color 0.1s;
}

.tree-row:hover {
    background: var(--bg-hover);
    color: var(--text-primary);
}

.tree-row.selected {
    background: var(--bg-active);
    color: var(--text-primary);
    font-weight: 500;
}

.tree-row.folder-focused {
    background: var(--bg-hover);
    color: var(--text-primary);
}

.tree-row.drop-target {
    background: var(--bg-drop);
    outline: 1px solid var(--accent);
}

.tree-chevron {
    width: 14px;
    height: 14px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--text-muted);
    flex-shrink: 0;
}

.tree-icon {
    color: var(--text-muted);
    display: inline-flex;
    align-items: center;
    flex-shrink: 0;
}

.tree-row.selected .tree-icon {
    color: var(--accent);
}

.tree-label {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
}

.tree-ext-badge {
    font-size: 9.5px;
    font-weight: 600;
    letter-spacing: 0.04em;
    text-transform: uppercase;
    color: var(--text-muted);
    padding: 1px 4px;
    border-radius: 3px;
    background: var(--bg-elevated);
}

.tree-inline-input {
    flex: 1;
    min-width: 0;
    height: 22px;
    padding: 0 6px;
    background: var(--bg-input);
    color: var(--text-primary);
    border: 1px solid var(--accent);
    border-radius: 3px;
    font-family: inherit;
    font-size: 12.5px;
    outline: none;
}

.vault-footer {
    height: 36px;
    padding: 0 8px;
    border-top: 1px solid var(--border);
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 6px;
    flex-shrink: 0;
}

.vault-switcher-btn {
    flex: 1;
    min-width: 0;
    display: inline-flex;
    align-items: center;
    gap: 7px;
    height: 26px;
    padding: 0 7px;
    border: none;
    background: transparent;
    color: var(--text-secondary);
    border-radius: var(--radius-xs);
    font-family: inherit;
    font-size: 12px;
    font-weight: 500;
    cursor: pointer;
    text-align: left;
}

.vault-switcher-btn:hover {
    background: var(--bg-hover);
    color: var(--text-primary);
}

.vault-switcher-name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
}

/* Center Editor + Preview Workspace */
.editor-workspace {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    background: var(--bg-canvas);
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
    overflow: hidden;
}

.editor-column.with-divider {
    border-right: 1px solid var(--border);
}

.editor-inner {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    width: 100%;
    max-width: 780px;
    margin: 0 auto;
    padding: 24px 32px 0;
}

.editor-column.with-divider .editor-inner {
    max-width: none;
    padding: 20px 26px 0;
}

/* Obsidian-style Inline Editable Note Title */
.note-title-input {
    width: 100%;
    border: none;
    outline: none;
    background: transparent;
    color: var(--text-primary);
    font-family: var(--font-sans);
    font-size: 26px;
    font-weight: 700;
    letter-spacing: -0.025em;
    padding: 0 0 12px;
    margin-bottom: 10px;
    border-bottom: 1px solid var(--border);
}

.note-title-input::placeholder {
    color: var(--text-muted);
}

.markdown-textarea {
    flex: 1;
    width: 100%;
    min-height: 60vh;
    resize: none;
    border: none;
    outline: none;
    background: transparent;
    color: var(--text-primary);
    font-family: var(--font-mono);
    font-size: 13.5px;
    line-height: 1.75;
    padding: 8px 0 64px;
}

.markdown-textarea::placeholder {
    color: var(--text-muted);
}

/* Unified Rich Markdown Editor Shell — Toolbar stays pinned while content scrolls */
.rich-editor-shell {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    background: var(--bg-canvas);
}

/* Sticky Markdown Formatting Toolbar pinned permanently at the top of the editor */
.md-format-toolbar {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 2px;
    padding: 6px 14px;
    background: var(--bg-header);
    border-bottom: 1px solid var(--border);
    flex-shrink: 0;
    user-select: none;
    z-index: 5;
}

.md-fmt-btn {
    height: 26px;
    min-width: 28px;
    padding: 0 8px;
    border-radius: var(--radius-xs);
    border: 1px solid transparent;
    background: transparent;
    color: var(--text-secondary);
    font-family: var(--font-sans);
    font-size: 12px;
    font-weight: 500;
    cursor: pointer;
    transition: background 0.12s, color 0.12s, border-color 0.12s;
}

.md-fmt-btn:hover {
    background: var(--bg-hover);
    color: var(--text-primary);
    border-color: var(--border);
}

.md-fmt-btn:active {
    background: var(--bg-active);
    color: var(--text-primary);
}

.md-fmt-sep {
    width: 1px;
    height: 15px;
    background: var(--border-strong);
    margin: 0 5px;
}

/* Single continuous scrollable viewport under the pinned toolbar */
.editor-scroll-viewport {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
}

.rich-editor-page {
    width: 100%;
    max-width: 780px;
    margin: 0 auto;
    padding: 26px 36px 96px;
    display: flex;
    flex-direction: column;
    flex: 1;
}

/* Continuous Obsidian-style rich editable Markdown surface */
.rich-md-editor {
    width: 100%;
    max-width: none;
    margin: 0;
    min-height: 55vh;
    outline: none;
    cursor: text;
    caret-color: var(--accent-hover);
}

.rich-md-editor:empty::before {
    content: attr(data-placeholder);
    color: var(--text-muted);
    pointer-events: none;
}

/* Preserved audio embed badge inside continuous rich editor */
.md-embed-token {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    margin: 8px 0;
    padding: 5px 10px;
    border-radius: var(--radius-sm);
    background: var(--bg-sidebar);
    border: 1px solid var(--border-strong);
    font-family: var(--font-sans);
    font-size: 12px;
    color: var(--text-secondary);
    user-select: none;
}

.md-embed-badge {
    font-size: 9.5px;
    font-weight: 700;
    letter-spacing: 0.06em;
    color: var(--accent-hover);
    background: var(--accent-soft);
    padding: 1px 6px;
    border-radius: 3px;
}

.md-embed-label {
    font-weight: 600;
    color: var(--text-primary);
}

.md-embed-path {
    font-family: var(--font-mono);
    font-size: 11px;
    color: var(--text-muted);
}

/* YAML Frontmatter Properties Bar */
.frontmatter-bar {
    max-width: 740px;
    margin: 4px auto 14px;
    padding: 8px 10px;
    border-radius: var(--radius-sm);
    background: var(--bg-sidebar);
    border: 1px solid var(--border);
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
}

.frontmatter-chip {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    padding: 2px 8px;
    border-radius: var(--radius-xs);
    background: var(--bg-elevated);
    border: 1px solid var(--border);
    font-size: 11.5px;
}

.frontmatter-key {
    color: var(--text-muted);
    font-weight: 600;
}

.frontmatter-val {
    color: var(--text-primary);
}

.preview-column {
    flex: 1;
    min-width: 0;
    overflow-y: auto;
    padding: 24px 36px 56px;
    background: var(--bg-canvas);
}

.preview-note-header {
    max-width: 740px;
    margin: 0 auto 14px;
    padding-bottom: 12px;
    border-bottom: 1px solid var(--border);
}

.preview-note-title {
    margin: 0;
    font-size: 26px;
    font-weight: 700;
    letter-spacing: -0.025em;
    color: var(--text-primary);
}

/* Complete CommonMark + GFM + Obsidian Markdown Typography */
.markdown-prose {
    max-width: 740px;
    margin: 0 auto;
    font-size: 15.5px;
    line-height: 1.78;
    color: var(--text-primary);
    word-wrap: break-word;
}

.markdown-prose h1,
.markdown-prose h2,
.markdown-prose h3,
.markdown-prose h4,
.markdown-prose h5,
.markdown-prose h6 {
    letter-spacing: -0.02em;
    font-weight: 700;
    line-height: 1.3;
    margin-top: 1.25em;
    margin-bottom: 0.45em;
    color: var(--text-primary);
}

.markdown-prose h1:first-child,
.markdown-prose h2:first-child,
.markdown-prose h3:first-child,
.markdown-prose p:first-child {
    margin-top: 0.25em;
}

.markdown-prose h1 { font-size: 1.85em; padding-bottom: 0.25em; border-bottom: 1px solid var(--border); }
.markdown-prose h2 { font-size: 1.45em; padding-bottom: 0.15em; border-bottom: 1px solid var(--border); }
.markdown-prose h3 { font-size: 1.22em; }
.markdown-prose h4 { font-size: 1.08em; }
.markdown-prose h5 { font-size: 0.98em; color: var(--text-secondary); }
.markdown-prose h6 { font-size: 0.9em; color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.04em; }

.markdown-prose p {
    margin: 0.65em 0;
}

.markdown-prose strong {
    font-weight: 700;
    color: var(--text-primary);
}

.markdown-prose em {
    font-style: italic;
}

.markdown-prose del {
    text-decoration: line-through;
    color: var(--text-muted);
}

.markdown-prose mark {
    background: rgba(245, 197, 66, 0.28);
    color: inherit;
    padding: 0 3px;
    border-radius: 3px;
}

.markdown-prose a {
    color: var(--accent-hover);
    text-decoration: underline;
    text-underline-offset: 2px;
}

.markdown-prose .md-wikilink {
    color: var(--accent-hover);
    background: var(--accent-soft);
    padding: 1px 5px;
    border-radius: 4px;
    font-weight: 500;
}

.markdown-prose ul,
.markdown-prose ol {
    margin: 0.65em 0;
    padding-left: 1.65em;
}

.markdown-prose ul {
    list-style-type: disc;
}

.markdown-prose ol {
    list-style-type: decimal;
}

.markdown-prose li {
    margin: 0.28em 0;
}

.markdown-prose li > input[type="checkbox"] {
    margin-right: 7px;
    accent-color: var(--accent);
}

.markdown-prose hr {
    border: none;
    border-top: 1px solid var(--border-strong);
    margin: 1.4em 0;
}

.markdown-prose code {
    background: var(--bg-elevated);
    border: 1px solid var(--border);
    border-radius: 4px;
    padding: 1.5px 5px;
    font-family: var(--font-mono);
    font-size: 0.87em;
}

.markdown-prose pre {
    background: var(--bg-sidebar);
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    padding: 12px 14px;
    margin: 0.9em 0;
    overflow-x: auto;
    line-height: 1.55;
}

.markdown-prose pre code {
    background: transparent;
    border: none;
    padding: 0;
    font-size: 13px;
}

.markdown-prose blockquote {
    border-left: 3px solid var(--accent);
    margin: 0.9em 0;
    padding: 6px 14px;
    color: var(--text-secondary);
    background: var(--bg-sidebar);
    border-radius: 0 var(--radius-xs) var(--radius-xs) 0;
}

.markdown-prose table {
    width: 100%;
    border-collapse: collapse;
    margin: 1em 0;
    font-size: 13.5px;
}

.markdown-prose th,
.markdown-prose td {
    border: 1px solid var(--border-strong);
    padding: 7px 10px;
    text-align: left;
}

.markdown-prose th {
    background: var(--bg-sidebar);
    font-weight: 600;
}

.empty-editor-state {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 12px;
    color: var(--text-muted);
    padding: 32px;
}

/* Inline Audio Player Card inside Markdown Preview */
.inline-player-card {
    max-width: 740px;
    margin: 16px auto;
    padding: 12px 14px;
    border-radius: var(--radius-md);
    background: var(--bg-sidebar);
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
    display: flex;
    align-items: center;
    gap: 7px;
    font-weight: 600;
    font-size: 13px;
}

.inline-player-path {
    font-size: 11px;
    color: var(--text-muted);
    font-family: var(--font-mono);
    margin-top: 2px;
}

.inline-player-wave {
    height: 28px;
    border-radius: var(--radius-xs);
    background: var(--bg-elevated);
    border: 1px solid var(--border);
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 11px;
    color: var(--text-muted);
}

/* Right TTS Studio Sidebar */
.right-sidebar {
    width: 300px;
    flex-shrink: 0;
    background: var(--bg-sidebar);
    border-left: 1px solid var(--border);
    display: flex;
    flex-direction: column;
    min-height: 0;
}

.sidebar-header {
    height: 36px;
    padding: 0 12px;
    border-bottom: 1px solid var(--border);
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex-shrink: 0;
}

.sidebar-title {
    font-size: 11px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--text-muted);
}

.tts-scroll {
    flex: 1;
    overflow-y: auto;
    padding: 12px;
    display: flex;
    flex-direction: column;
    gap: 12px;
}

.studio-section {
    background: var(--bg-elevated);
    border: 1px solid var(--border);
    border-radius: var(--radius-md);
    padding: 11px 12px;
    display: flex;
    flex-direction: column;
    gap: 10px;
}

.studio-label {
    font-size: 10.5px;
    font-weight: 600;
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
    gap: 4px;
}

.field-label {
    font-size: 11.5px;
    color: var(--text-secondary);
    display: flex;
    justify-content: space-between;
}

.chip-row {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
}

.tag-chip {
    border: 1px solid var(--border-strong);
    background: var(--bg-input);
    color: var(--text-secondary);
    border-radius: var(--radius-xs);
    padding: 3px 7px;
    font-family: var(--font-mono);
    font-size: 11px;
    cursor: pointer;
    transition: border-color 0.12s, color 0.12s, background 0.12s;
}

.tag-chip:hover {
    border-color: var(--accent);
    color: var(--accent-hover);
    background: var(--accent-soft);
}

.caveat-note {
    font-size: 11px;
    line-height: 1.45;
    color: var(--text-secondary);
    background: var(--warning-soft);
    border-left: 2px solid var(--warning);
    border-radius: 0 var(--radius-xs) var(--radius-xs) 0;
    padding: 7px 9px;
}

/* Bottom Status Bar (VS Code / Obsidian style) */
.status-bar {
    height: 25px;
    padding: 0 12px;
    background: var(--bg-sidebar);
    border-top: 1px solid var(--border);
    display: flex;
    align-items: center;
    justify-content: space-between;
    font-size: 11px;
    color: var(--text-muted);
    flex-shrink: 0;
    user-select: none;
}

.status-group {
    display: flex;
    align-items: center;
    gap: 12px;
}

.status-btn {
    border: none;
    background: transparent;
    color: var(--text-secondary);
    font-family: inherit;
    font-size: 11px;
    display: inline-flex;
    align-items: center;
    gap: 5px;
    padding: 2px 5px;
    border-radius: 3px;
    cursor: pointer;
}

.status-btn:hover {
    background: var(--bg-hover);
    color: var(--text-primary);
}

/* Floating Context Menus (Vault & Editor) */
.context-backdrop {
    position: fixed;
    inset: 0;
    z-index: 900;
}

.context-menu {
    position: fixed;
    z-index: 901;
    min-width: 215px;
    background: var(--bg-elevated);
    border-radius: var(--radius-md);
    box-shadow: var(--shadow-menu);
    padding: 4px;
    display: flex;
    flex-direction: column;
    gap: 1px;
}

.context-item {
    border: none;
    background: transparent;
    color: var(--text-primary);
    text-align: left;
    padding: 6px 9px;
    border-radius: var(--radius-xs);
    font-family: inherit;
    font-size: 12px;
    cursor: pointer;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
}

.context-item-left {
    display: inline-flex;
    align-items: center;
    gap: 8px;
}

.context-item:hover {
    background: var(--accent-soft);
    color: var(--accent-hover);
}

.context-item.danger {
    color: var(--danger);
}

.context-item.danger:hover {
    background: var(--danger-soft);
    color: var(--danger);
}

.context-shortcut {
    font-size: 10.5px;
    color: var(--text-muted);
    font-family: var(--font-mono);
}

.context-divider {
    height: 1px;
    background: var(--border);
    margin: 4px 6px;
}

.context-section-title {
    font-size: 10px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--text-muted);
    padding: 4px 9px 2px;
}

/* Modals */
.modal-overlay {
    position: fixed;
    inset: 0;
    z-index: 1000;
    background: rgba(0, 0, 0, 0.58);
    backdrop-filter: blur(4px);
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 20px;
}

.modal-window {
    width: min(820px, 94vw);
    max-height: 85vh;
    background: var(--bg-sidebar);
    border-radius: var(--radius-lg);
    box-shadow: var(--shadow-modal);
    display: flex;
    flex-direction: column;
    overflow: hidden;
}

.modal-window.modal-compact {
    width: min(420px, 92vw);
}

.modal-header {
    padding: 14px 18px;
    border-bottom: 1px solid var(--border);
    display: flex;
    align-items: center;
    justify-content: space-between;
}

.modal-header h2 {
    margin: 0;
    font-size: 14.5px;
    font-weight: 600;
}

.modal-tabs {
    display: flex;
    gap: 2px;
    padding: 8px 18px 0;
    border-bottom: 1px solid var(--border);
}

.modal-tab {
    border: none;
    background: transparent;
    color: var(--text-secondary);
    padding: 7px 12px;
    font-family: inherit;
    font-size: 12.5px;
    font-weight: 500;
    border-bottom: 2px solid transparent;
    cursor: pointer;
}

.modal-tab.active {
    color: var(--text-primary);
    border-bottom-color: var(--accent);
}

.modal-body {
    flex: 1;
    overflow-y: auto;
    padding: 16px 18px;
    display: flex;
    flex-direction: column;
    gap: 12px;
}

.modal-footer {
    padding: 12px 18px;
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
    padding: 13px 15px;
    display: flex;
    flex-direction: column;
    gap: 9px;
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
    gap: 10px;
}

/* Status Toast */
.toast-banner {
    position: fixed;
    bottom: 36px;
    right: 16px;
    z-index: 1200;
    background: var(--bg-elevated);
    border: 1px solid var(--border-strong);
    border-left: 3px solid var(--accent);
    color: var(--text-primary);
    padding: 9px 12px;
    border-radius: var(--radius-sm);
    box-shadow: var(--shadow-menu);
    font-size: 12px;
    display: flex;
    align-items: center;
    gap: 10px;
    max-width: 420px;
}

/* Interactive Inline Audio Waveform Scrubber & Drawers */
.waveform-bars {
    display: flex;
    align-items: center;
    gap: 2px;
    height: 36px;
    padding: 4px 6px;
    border-radius: var(--radius-sm);
    background: var(--bg-input);
    border: 1px solid var(--border);
    cursor: pointer;
}

.wave-bar-btn {
    flex: 1;
    height: 100%;
    padding: 0;
    border: none;
    background: transparent;
    display: flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
}

.wave-bar-fill {
    width: 100%;
    min-height: 3px;
    border-radius: 2px;
    background: var(--border-strong);
    transition: background 0.1s ease, transform 0.1s ease;
}

.wave-bar-fill.played {
    background: var(--accent);
}

.wave-bar-btn:hover .wave-bar-fill {
    background: var(--accent-hover);
    transform: scaleY(1.12);
}

.inline-player-controls {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
}

.inline-player-time {
    font-family: var(--font-mono);
    font-size: 11px;
    color: var(--text-muted);
}

.inline-drawer {
    font-size: 12px;
    line-height: 1.6;
    color: var(--text-secondary);
    background: var(--bg-input);
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    padding: 10px 12px;
}

.inline-meta-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 6px 14px;
    font-size: 11.5px;
}

.inline-meta-key {
    color: var(--text-muted);
    margin-right: 6px;
}

/* Obsidian-style Editor Tab Bar */
.tab-bar {
    height: 36px;
    background: var(--bg-sidebar);
    border-bottom: 1px solid var(--border);
    display: flex;
    align-items: stretch;
    overflow-x: auto;
    overflow-y: hidden;
    flex-shrink: 0;
    user-select: none;
    padding: 0 6px;
    gap: 2px;
}

.tab-bar::-webkit-scrollbar {
    height: 3px;
}

.editor-tab {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    min-width: 110px;
    max-width: 220px;
    padding: 0 8px 0 11px;
    margin-top: 4px;
    border-radius: var(--radius-sm) var(--radius-sm) 0 0;
    border: 1px solid transparent;
    border-bottom: none;
    background: transparent;
    color: var(--text-muted);
    font-size: 12px;
    font-weight: 500;
    cursor: pointer;
    position: relative;
    transition: background 0.12s, color 0.12s;
}

.editor-tab:hover {
    background: var(--bg-hover);
    color: var(--text-secondary);
}

.editor-tab.active {
    background: var(--bg-canvas);
    color: var(--text-primary);
    border-color: var(--border);
}

.editor-tab-title {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
}

.editor-tab-close {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 18px;
    height: 18px;
    border: none;
    background: transparent;
    color: var(--text-muted);
    border-radius: 3px;
    cursor: pointer;
    opacity: 0.65;
    flex-shrink: 0;
}

.editor-tab-close:hover {
    background: var(--bg-hover);
    color: var(--text-primary);
    opacity: 1;
}

.tab-add-btn {
    align-self: center;
    margin-left: 2px;
}

/* In-Note Embedded Audio Strip (visible directly in Edit, Split & Reading) */
.note-audio-dock {
    margin: 2px 0 14px;
    display: flex;
    flex-direction: column;
    gap: 10px;
}

.note-audio-dock .inline-player-card {
    max-width: none;
    margin: 0;
}

/* Dedicated Audio File Tab View */
.audio-tab-scroll {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 28px 36px 48px;
    background: var(--bg-canvas);
}

.audio-tab-container {
    max-width: 780px;
    margin: 0 auto;
    display: flex;
    flex-direction: column;
    gap: 18px;
}

.audio-hero-card {
    background: var(--bg-sidebar);
    border: 1px solid var(--border-strong);
    border-radius: var(--radius-lg);
    padding: 20px;
    display: flex;
    flex-direction: column;
    gap: 16px;
}

.audio-hero-top {
    display: flex;
    gap: 18px;
    align-items: center;
}

.audio-cover-box {
    width: 84px;
    height: 84px;
    border-radius: var(--radius-md);
    background: var(--bg-elevated);
    border: 1px solid var(--border);
    display: flex;
    align-items: center;
    justify-content: center;
    overflow: hidden;
    flex-shrink: 0;
    color: var(--accent);
}

.audio-cover-box img {
    width: 100%;
    height: 100%;
    object-fit: cover;
}

.audio-hero-meta {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 5px;
}

.audio-hero-title {
    margin: 0;
    font-size: 20px;
    font-weight: 700;
    letter-spacing: -0.02em;
    color: var(--text-primary);
}

.audio-hero-sub {
    font-size: 12.5px;
    color: var(--text-secondary);
}

.audio-waveform-lg {
    height: 54px;
}

.audio-transcript-card {
    background: var(--bg-sidebar);
    border: 1px solid var(--border);
    border-radius: var(--radius-md);
    padding: 16px 18px;
    display: flex;
    flex-direction: column;
    gap: 10px;
}

.audio-transcript-body {
    font-size: 14px;
    line-height: 1.75;
    color: var(--text-primary);
    white-space: pre-wrap;
}

/* One-Click Installer Progress Bar & CPU Synthesis Busy Banner */
.install-progress-wrap {
    display: flex;
    flex-direction: column;
    gap: 5px;
}

.install-progress-track {
    width: 100%;
    height: 6px;
    border-radius: 999px;
    background: var(--bg-input);
    border: 1px solid var(--border);
    overflow: hidden;
}

.install-progress-fill {
    height: 100%;
    background: var(--accent);
    transition: width 0.16s ease;
}

.install-error-note {
    font-size: 11.5px;
    line-height: 1.45;
    color: var(--danger);
    background: var(--danger-soft);
    border-left: 2px solid var(--danger);
    border-radius: 0 var(--radius-xs) var(--radius-xs) 0;
    padding: 7px 9px;
}

.synth-busy-banner {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 10px;
    border-radius: var(--radius-sm);
    background: var(--accent-soft);
    border: 1px solid var(--accent-border);
    color: var(--accent-hover);
    font-size: 11.5px;
    font-weight: 500;
}

/* Minimal Scrollbars */
::-webkit-scrollbar {
    width: 6px;
    height: 6px;
}
::-webkit-scrollbar-track {
    background: transparent;
}
::-webkit-scrollbar-thumb {
    background: rgba(148, 163, 184, 0.20);
    border-radius: 3px;
}
::-webkit-scrollbar-thumb:hover {
    background: rgba(148, 163, 184, 0.36);
}
"#;
