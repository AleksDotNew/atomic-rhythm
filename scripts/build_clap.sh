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

# 1. Compile release binary
cargo build --release -p atomic-rhythm-clap

# 2. Determine OS-specific source and destination paths
OS_NAME="$(uname -s)"
case "$OS_NAME" in
    Darwin*)
        SRC_LIB="$REPO_ROOT/target/release/libatomic_rhythm_clap.dylib"
        CLAP_DIR="$HOME/Library/Audio/Plug-Ins/CLAP"
        DEST_BUNDLE="$CLAP_DIR/AtomicRhythm.clap"
        ;;
    Linux*)
        SRC_LIB="$REPO_ROOT/target/release/libatomic_rhythm_clap.so"
        CLAP_DIR="$HOME/.clap"
        DEST_BUNDLE="$CLAP_DIR/AtomicRhythm.clap"
        ;;
    MINGW*|MSYS*|CYGWIN*)
        SRC_LIB="$REPO_ROOT/target/release/atomic_rhythm_clap.dll"
        CLAP_DIR="${COMMONPROGRAMFILES:-C:/Program Files/Common Files}/CLAP"
        DEST_BUNDLE="$CLAP_DIR/AtomicRhythm.clap"
        ;;
    *)
        echo "Error: Unsupported operating system: $OS_NAME" >&2
        exit 1
        ;;
esac

if [[ ! -f "$SRC_LIB" ]]; then
    echo "Error: Compiled artifact not found at $SRC_LIB" >&2
    exit 1
fi

# 3. Create destination directory if needed
echo "Ensuring CLAP directory exists: $CLAP_DIR"
if ! mkdir -p "$CLAP_DIR" 2>/dev/null; then
    echo "Warning: Could not create $CLAP_DIR directly (sandbox or permission restriction)." >&2
    echo "Please ensure you have write permissions or run outside the sandbox." >&2
    exit 1
fi

# 4. Copy artifact to CLAP destination
echo "Installing Atomic Rhythm to: $DEST_BUNDLE"
if ! cp "$SRC_LIB" "$DEST_BUNDLE" 2>/dev/null; then
    echo "Warning: Failed to copy to $DEST_BUNDLE (sandbox or permission restriction)." >&2
    echo "Please run this script with appropriate privileges or outside sandbox." >&2
    exit 1
fi

# 5. Verify installation
if [[ -f "$DEST_BUNDLE" ]]; then
    FILE_SIZE="$(du -h "$DEST_BUNDLE" | cut -f1)"
    echo "=================================================="
    echo " Successfully installed Atomic Rhythm CLAP plugin!"
    echo " Location: $DEST_BUNDLE"
    echo " Size:     $FILE_SIZE"
    if command -v file >/dev/null 2>&1; then
        echo " Info:     $(file "$DEST_BUNDLE")"
    fi
    echo "=================================================="
else
    echo "Error: Installation verification failed ($DEST_BUNDLE missing)." >&2
    exit 1
fi
