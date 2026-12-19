#!/usr/bin/env bash
set -euo pipefail

# Cardea v1.3.1 — End-to-End Feature & Headless Verification Demo
#
# Usage:
#   ./demo.sh                 # Run full non-interactive demo & headless UI checks
#   INTERACTIVE=1 ./demo.sh   # Also launch Cardea interactively in the demo sandbox

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$ROOT_DIR"

BOLD='\033[1m'
CYAN='\033[1;36m'
GREEN='\033[1;32m'
DIM='\033[2m'
RESET='\033[0m'

step() {
    printf "\n${CYAN}==> %s${RESET}\n" "$1"
}

ok() {
    printf "${GREEN}  ✓ %s${RESET}\n" "$1"
}

DEMO_DIR="$(mktemp -d "${TMPDIR:-/tmp}/cardea-demo.XXXXXX")"
trap 'rm -rf "$DEMO_DIR"' EXIT

printf "${BOLD}================================================================${RESET}\n"
printf "${BOLD}  Cardea — Desktop-Style Terminal File Explorer Demo (v1.3.1)${RESET}\n"
printf "${BOLD}================================================================${RESET}\n"

# 1. Build debug binary if not present
step "1. Building Cardea binary"
cargo build --offline --quiet
BIN="$ROOT_DIR/target/debug/cardea"
ok "Built binary at $BIN"

# 2. CLI version & help
step "2. Inspecting CLI metadata (--version & --help)"
"$BIN" --version
"$BIN" --help | awk 'NR<=22'
ok "CLI flags verified"

# 3. Shell completions & manpage generation
step "3. Generating shell completions & man page"
BASH_COMP="$DEMO_DIR/cardea.bash"
ZSH_COMP="$DEMO_DIR/_cardea"
FISH_COMP="$DEMO_DIR/cardea.fish"
MAN_PAGE="$DEMO_DIR/cardea.1"

"$BIN" --generate-completions bash > "$BASH_COMP"
"$BIN" --generate-completions zsh > "$ZSH_COMP"
"$BIN" --generate-completions fish > "$FISH_COMP"
"$BIN" --generate-manpage > "$MAN_PAGE"

test -s "$BASH_COMP" && test -s "$ZSH_COMP" && test -s "$FISH_COMP" && test -s "$MAN_PAGE"
ok "Generated bash ($(wc -l < "$BASH_COMP") lines), zsh ($(wc -l < "$ZSH_COMP") lines), fish ($(wc -l < "$FISH_COMP") lines), and manpage ($(wc -l < "$MAN_PAGE") lines)"

# 4. Prepare a rich sample workspace showcasing Cardea features
step "4. Creating rich sample workspace in $DEMO_DIR/workspace"
WS="$DEMO_DIR/workspace"
mkdir -p "$WS/src" "$WS/docs" "$WS/media" "$WS/batch"

cat > "$WS/src/main.rs" <<'EOF'
fn main() {
    println!("Hello from Cardea v1.3.0!");
}
EOF

cat > "$WS/docs/GUIDE.md" <<'EOF'
# Cardea Quick Tour

- **Preview Scroll**: Press `v` then `j`/`k`, `PageDown`/`PageUp`, or `g`/`G`.
- **Git Diff**: Open context menu (`m`) → `Git Diff` on modified tracked files.
- **Persistent Bookmarks**: Press `Ctrl+B` on any folder to pin/unpin in Quick Access.
- **Batch Regex Rename**: Press `Ctrl+R` for live `old → new` preview and collision checks.
- **Async Compression**: Press `Alt+C` to archive via the background job queue (`Ctrl+J`).
- **Folder Size**: Press `Alt+S` to calculate recursive size (symlink & hardlink safe).
EOF

for i in 01 02 03; do
    printf "Sample report %s\n" "$i" > "$WS/batch/report_${i}.txt"
done

# Binary fixture for hex dump preview
printf '\x7fELF\x02\x01\x01\x00CARDEA_BIN_FIXTURE\x00\xff\xfe' > "$WS/media/sample.bin"

# Archive fixture for read-only archive preview
tar -czf "$WS/media/bundle.tar.gz" -C "$WS/batch" report_01.txt report_02.txt

# Non-executable AppImage fixture
cat > "$WS/DemoTool.AppImage" <<'EOF'
#!/bin/sh
echo "Demo AppImage fixture"
EOF

# Initialize Git repo with a modified file + untracked file
git -C "$WS" init -q
git -C "$WS" config user.email "demo@cardea.local"
git -C "$WS" config user.name "Cardea Demo"
git -C "$WS" add src/main.rs docs/GUIDE.md
git -C "$WS" commit -q -m "Initial demo workspace"
cat > "$WS/src/main.rs" <<'EOF'
fn main() {
    println!("Hello from Cardea v1.3.0 — live colored Git Diff!");
}
EOF
ok "Populated workspace with Git repo, Rust/Markdown, binary hex, tar.gz archive, batch files, and AppImage fixture"

# 5. Run headless TUI feature showcase via Ratatui TestBackend
step "5. Running headless TUI showcase (TestBackend)"
cargo test --offline --test ui_test -- \
    test_preview_scrolling_keyboard_and_mouse \
    test_async_git_status_and_colored_diff_preview \
    test_persistent_custom_bookmarks_pin_unpin \
    test_sidebar_quick_access_context_menu_reorder_and_remove \
    test_batch_rename_ctrl_r_and_live_modal_preview \
    test_async_compress_alt_c_via_ops_worker \
    test_async_dir_size_cut_styling_and_root_title \
    test_dual_pane_f5_f6_cross_pane_transfer \
    test_syntax_highlighted_preview \
    test_archive_preview_listing \
    test_binary_hex_dump_preview \
    test_appimage_open_confirmation_and_auto_run \
    --nocapture
ok "All headless TUI feature verifications passed"

# 6. Optional interactive launch
if [ "${INTERACTIVE:-0}" = "1" ]; then
    step "6. Launching Cardea interactively in $WS (press 'q' to quit)"
    "$BIN" --preview "$WS"
else
    printf "\n${DIM}Tip: Run 'INTERACTIVE=1 ./demo.sh' in a terminal to explore the generated workspace live.${RESET}\n"
fi

printf "\n${GREEN}${BOLD}Cardea v1.3.1 demo completed successfully!${RESET}\n"
