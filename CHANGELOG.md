# Changelog

All notable changes to **Cardea** will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

---

## [1.3.1] - 2026-12-19

### Added
- **Custom Quick Access Sidebar Polish** ([#1](https://github.com/Luciano-Sparti/cardea/issues/1)):
  - Added shorthand `[sidebar].quick_access = [...]` configuration support in `~/.config/cardea/config.toml` alongside `[[bookmarks]]`, with automatic `~` home-directory expansion for both.
  - Added sidebar keyboard context menu trigger (`m` / `Menu` / `Shift+F10`) alongside right-click, exposing **Remove Bookmark**, **Move Bookmark Up**, and **Move Bookmark Down**.
  - Added direct sidebar bookmark reordering via `Alt+↑`/`Alt+↓` and `Shift+K`/`Shift+J`, persisted immediately to `config.toml`.

## [1.3.0] - 2026-12-19

### Added
- **Scrollable Preview Panel & Async Colored Git Diff Viewer**:
  - Added full keyboard (`j`/`k`/`↑`/`↓`, `PageUp`/`PageDown`, `Ctrl+D`/`Ctrl+U`, `g`/`Home`, `G`/`End`) and mouse-wheel scrolling to the Preview drawer with live viewport indicators (`start–end/total`) in the border title.
  - Moved `git status` and `git diff` execution onto Tokio blocking worker threads (`GitStatusLoaded`, `GitDiffLoaded`) so large repositories never block the UI loop.
  - Fixed `Git Diff` preview rendering so stale syntax/image/hex previews are cleared, `maybe_request_preview()` does not overwrite active diffs, and unified diff lines are color-coded (`+`, `-`, `@@`, headers).
- **Persistent Custom Bookmarks**:
  - Added `[[bookmarks]]` persistence in `~/.config/cardea/config.toml`.
  - Press `Ctrl+B` (or use `Pin to Quick Access` / `Remove Bookmark` in the context menu) to pin or unpin directories in Quick Access across sessions.
- **Live Batch Regex Rename Preview & Non-Blocking Compression**:
  - Wired `Ctrl+R` (Batch Regex Rename) and `Alt+C` (Compress selection) in the main table.
  - Upgraded the Batch Regex Rename modal with a live `old → new` preview table, inline regex error feedback, collision warnings, and two-phase staged renaming for overlapping target chains.
  - Dispatched archive compression through `OpsWorker::compress` so compression runs asynchronously with progress tracking in the status bar and `Ctrl+J` background job queue.
- **Async Recursive Directory Size & Visual Polish**:
  - Press `Alt+S` (or `Calculate Size` in the context menu) to compute recursive directory sizes asynchronously (symlink-cycle safe and Unix hardlink deduplicated) and display them in both the table and preview metadata header.
  - Added dimmed/italic styling and a cut indicator for cut clipboard items in the file table.
  - Fixed blank root `/` titles in the table header and tab bar, and corrected tab-bar clipping math.
- **Demo Script**: Added executable [`demo.sh`](demo.sh) showcasing CLI flags, completion/manpage generation, headless UI/feature verification, and an optional interactive sandbox tour.

## [1.2.1] - 2026-12-01

### Changed
- Migrated 7z archive decoding from `sevenz-rust` to `sevenz-rust2` and bumped MSRV to Rust 1.93.
- Updated dependencies (`zip`, `ratatui-image`, `tokio`, `clap`) for security and compatibility.

## [1.2.0] - 2026-11-30

### Added
- **Direct AppImage Execution**:
  - Opening an `.AppImage` file (via `Enter`, `l`, `→`, double-click, or context menu) now executes it directly instead of delegating to `xdg-open`.
  - Detached execution isolates stdio (`stdin`/`stdout`/`stderr` redirected to null) and process group so launched applications never corrupt the TUI or terminate when Cardea exits.
  - Non-executable `.AppImage` files display a confirmation modal offering to add executable permissions (`+x`) and launch the application immediately.
  - Context menu labels the primary action as `󰐊 Run AppImage` when targeting `.AppImage` files.

## [1.1.0] - 2026-09-30

### Added
- **Git Integration & Status Badges**:
  - Live Git repository detection and file status tracking in `src/fs/git.rs`.
  - Color-coded badges in file table: modified (`M`), untracked (`?`), staged (`+`), and deleted (`D`).
  - Active branch and ahead/behind sync counts in the bottom status line (` main [⇡1 ⇣2]`).
  - Interactive Git Diff inspection in the preview pane via context menu (`󰊢 Git Diff`).
- **Batch Regex Rename Modal**:
  - Multi-file renaming engine with regex capture group substitution and collision prevention in `src/fs/ops.rs`.
  - Triggered automatically via `F2` when multiple files are selected, or via context menu.
- **Native Archive Creation & Compression**:
  - Direct archive creation for `.tar.gz`, `.zip`, `.tar.xz`, and `.tar` using pure Rust encoders (`flate2`, `zip`, `xz2`, `tar`).
  - Added "󰛫 Compress to Archive…" action in context menu.

## [1.0.3] - 2026-08-27

### Added
- **Copy File Path Context Menu Action**: Added a dedicated "Copy file path" action to the right-click and keyboard context menu (`m`) allowing users to copy the absolute filesystem path of selected files/folders directly to the system clipboard (Wayland `wl-copy`, X11 `xclip`/`xsel`, macOS `pbcopy`, Windows `clip.exe`, and terminal OSC 52 sequence).
- **Crate Assets Inclusion**: Added `assets/**/*` to `Cargo.toml` package inclusions.

## [1.0.0] - 2026-08-27

### Initial Release
- **Cardea**: Renamed from *Fenestra* (named after the Roman goddess of thresholds, hinges, and doorways).
- **Desktop-Style Shell**: Hierarchical collapsible tree sidebar, sortable details table with virtual scrolling for 100k+ files, and clickable breadcrumb chips with sibling directory dropdown popovers.
- **Hybrid Input**: Seamless mouse ergonomics (click, double-click, drag & drop, column resize) paired with complete Vim/arrow keyboard controls.
- **Multimodal File Previews**:
  - Syntax highlighting via `syntect` for code and formatted documents.
  - Formatted Markdown renderer (`src/ui/markdown.rs`).
  - Terminal image previews (Kitty graphics, Sixel, iTerm2, and unicode halfblock fallback via `ratatui-image`).
  - Read-only archive content listings (`.zip`, `.tar`, `.tar.gz`, `.tar.xz`, `.7z`).
  - Built-in `xxd`-style binary hex dump viewer.
  - Off-thread MIME guessing and SHA-256 digest computation.
- **Safe Async Operations**:
  - Non-blocking batch copy, move, cut, and paste on dedicated Tokio worker threads.
  - Safe deletion default via Freedesktop System Trash (`trash-rs`) with confirmed permanent delete (`Shift+Delete`).
  - Conflict resolution prompts (Overwrite, Skip, Auto-Rename) and background job queue (`Ctrl+J`) with cooperative cancellation.
- **Multi-Tab & Dual-Pane**:
  - Multi-tab management (`Ctrl+T`, `Ctrl+W`, `Ctrl+Tab`, `Alt+1..9`) with independent directory and navigation state.
  - Split Commander dual-pane mode (`F3`) with cross-pane transfer shortcuts (`F5`, `F6`).
- **Dynamic Theming**:
  - Live inotify hot-reload watching Omarchy system theme (`~/.config/omarchy/current/theme`).
  - Curated built-in palettes: Catppuccin Mocha/Latte, Tokyo Night, Gruvbox Dark, Nord, Solarized, and ANSI fallback.
  - Support for `$NO_COLOR`, automatic RGB degradation to 16 ANSI colors on non-truecolor terminals, and custom TOML hex color overrides.
- **CLI & Discovery**:
  - Interactive keybinding cheat sheet (`?` / `F1`) and modifier discovery popup on incomplete chords.
  - Shell completion generation (`--generate-completions [bash|zsh|fish|elvish|powershell]`).
  - Automated man page generation (`--generate-manpage`).
