#!/usr/bin/env bash
# ==============================================================================
# build_clap.sh — Build and install Atomic Rhythm CLAP Note FX plugin
# ==============================================================================
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$REPO_ROOT"

echo "=================================================="
echo " Building Atomic Rhythm CLAP Plugin (Release) "
echo "=================================================="

# 1. Compile and bundle release artifact
if ! command -v cargo-nih-plug >/dev/null 2>&1; then
    echo "cargo-nih-plug not found. Installing bundler..."
    cargo install --path "$HOME/.cargo/git/checkouts/nih-plug-d4210f82e920295f/de42101/cargo_nih_plug" 2>/dev/null || cargo install --git https://github.com/robbert-vdh/nih-plug.git cargo-nih-plug
fi

echo "Bundling Atomic Rhythm CLAP plugin..."
cargo nih-plug bundle atomic-rhythm-clap --release

# 2. Determine OS-specific source and destination paths
OS_NAME="$(uname -s)"
case "$OS_NAME" in
    Darwin*)
        SRC_BUNDLE="$REPO_ROOT/target/bundled/Atomic Rhythm.clap"
        CLAP_DIR="$HOME/Library/Audio/Plug-Ins/CLAP"
        DEST_BUNDLE="$CLAP_DIR/Atomic Rhythm.clap"
        ;;
    Linux*)
        SRC_BUNDLE="$REPO_ROOT/target/bundled/Atomic Rhythm.clap"
        CLAP_DIR="$HOME/.clap"
        DEST_BUNDLE="$CLAP_DIR/Atomic Rhythm.clap"
        ;;
    MINGW*|MSYS*|CYGWIN*)
        SRC_BUNDLE="$REPO_ROOT/target/bundled/Atomic Rhythm.clap"
        CLAP_DIR="${COMMONPROGRAMFILES:-C:/Program Files/Common Files}/CLAP"
        DEST_BUNDLE="$CLAP_DIR/Atomic Rhythm.clap"
        ;;
    *)
        echo "Error: Unsupported operating system: $OS_NAME" >&2
        exit 1
        ;;
esac

if [[ ! -e "$SRC_BUNDLE" ]]; then
    # Fallback to un-spaced name if bundler.toml wasn't applied
    SRC_BUNDLE="$REPO_ROOT/target/bundled/atomic-rhythm-clap.clap"
fi

if [[ ! -e "$SRC_BUNDLE" ]]; then
    echo "Error: Compiled bundle not found at $SRC_BUNDLE" >&2
    exit 1
fi

# 3. Create destination directory if needed
echo "Ensuring CLAP directory exists: $CLAP_DIR"
mkdir -p "$CLAP_DIR"

# 4. Copy artifact to CLAP destination (support directory bundles)
echo "Installing Atomic Rhythm to: $DEST_BUNDLE"
rm -rf "$DEST_BUNDLE" "$CLAP_DIR/AtomicRhythm.clap"
cp -R "$SRC_BUNDLE" "$DEST_BUNDLE"

# 5. Verify installation
if [[ -e "$DEST_BUNDLE" ]]; then
    FILE_SIZE="$(du -sh "$DEST_BUNDLE" | cut -f1)"
    echo "=================================================="
    echo " Successfully installed Atomic Rhythm CLAP plugin!"
    echo " Location: $DEST_BUNDLE"
    echo " Size:     $FILE_SIZE"
    if [[ "$OS_NAME" =~ "Darwin" ]] && command -v codesign >/dev/null 2>&1; then
        codesign -v -v "$DEST_BUNDLE" 2>&1 | head -n 2
    fi
    echo "=================================================="
else
    echo "Error: Installation verification failed ($DEST_BUNDLE missing)." >&2
    exit 1
fi
