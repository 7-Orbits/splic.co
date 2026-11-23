#!/usr/bin/env bash
# Install Splic desktop integration (icons + .desktop entry) for the current user.
#
# Usage:
#   ./install-desktop.sh               # installs to ~/.local
#   ./install-desktop.sh --uninstall   # removes all installed files
#
# After installation, restart GNOME Shell (Alt+F2 → 'r' + Enter, or log out/in)
# or run:  gtk-update-icon-cache -q -t -f ~/.local/share/icons/hicolor
# to make the dock/launcher pick up the Splic logo immediately.

set -euo pipefail

SCRIPT_DIR="$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd -P)"
ASSETS_DIR="$SCRIPT_DIR/assets"
ICONS_DIR="$ASSETS_DIR/icons"
PREFIX="${HOME:?HOME is not set}/.local"
APP_ID="splic"
DESKTOP_FILE="$ASSETS_DIR/$APP_ID.desktop"
BINARY_NAME="splic_desktop"

# Icon sizes shipped in assets/icons/
SIZES=(16 24 32 48 64 128 256 512)

uninstall() {
    echo "Removing Splic desktop integration from $PREFIX..."
    rm -f "$PREFIX/share/applications/$APP_ID.desktop"
    rm -f "$PREFIX/share/applications/${BINARY_NAME}.desktop"
    for size in "${SIZES[@]}"; do
        rm -f "$PREFIX/share/icons/hicolor/${size}x${size}/apps/$APP_ID.png"
        rm -f "$PREFIX/share/icons/hicolor/${size}x${size}/apps/${BINARY_NAME}.png"
    done
    # Also remove any extra sizes that may have been generated
    rm -f "$PREFIX/share/icons/hicolor/96x96/apps/$APP_ID.png"
    rm -f "$PREFIX/share/icons/hicolor/96x96/apps/${BINARY_NAME}.png"
    refresh_caches
    echo "Uninstall complete."
}

refresh_caches() {
    if command -v gtk-update-icon-cache > /dev/null 2>&1; then
        gtk-update-icon-cache -q -t -f "$PREFIX/share/icons/hicolor" \
            || echo "warning: icon cache refresh failed" >&2
    fi
    if command -v update-desktop-database > /dev/null 2>&1; then
        update-desktop-database -q "$PREFIX/share/applications" \
            || echo "warning: desktop database update failed" >&2
    fi
}

if [[ "${1:-}" == "--uninstall" ]]; then
    uninstall
    exit 0
fi

echo "Installing Splic desktop integration into $PREFIX..."

# --- Icons ---
# Install each pre-built size from assets/icons/<NxN>/splic.png.
# Install under both 'splic' (Icon= name in .desktop) and 'splic_desktop'
# (matches the binary name that winit reports as WM_CLASS on X11, so GNOME
# can correlate the running window to this .desktop entry for the dock icon).
for size in "${SIZES[@]}"; do
    src="$ICONS_DIR/${size}x${size}/splic.png"
    dest_dir="$PREFIX/share/icons/hicolor/${size}x${size}/apps"
    mkdir -p "$dest_dir"
    install -m644 "$src" "$dest_dir/$APP_ID.png"
    install -m644 "$src" "$dest_dir/${BINARY_NAME}.png"
done

# 96×96 is not shipped pre-built but GNOME Shell and some panel apps look for
# it. Generate it on-the-fly from the 128×128 source using Python + Pillow
# (already available on most Ubuntu systems as python3-pil).
SRC_128="$ICONS_DIR/128x128/splic.png"
DEST_96_DIR="$PREFIX/share/icons/hicolor/96x96/apps"
mkdir -p "$DEST_96_DIR"
if python3 -c "from PIL import Image; \
    img = Image.open('$SRC_128').resize((96,96), Image.LANCZOS); \
    img.save('$DEST_96_DIR/$APP_ID.png', 'PNG'); \
    img.save('$DEST_96_DIR/${BINARY_NAME}.png', 'PNG'); \
    print('Generated 96x96 icons')" 2>/dev/null; then
    : # success message already printed
else
    # Pillow not available; fall back to 128x128 copy
    install -m644 "$SRC_128" "$DEST_96_DIR/$APP_ID.png"
    install -m644 "$SRC_128" "$DEST_96_DIR/${BINARY_NAME}.png"
    echo "note: Pillow not found — 96x96 slot filled with 128x128 source"
fi

# --- Desktop entry ---
APPS_DIR="$PREFIX/share/applications"
mkdir -p "$APPS_DIR"
# Rewrite the Exec line to use an absolute path to the debug binary so the
# application menu entry works without modifying PATH.
BINARY_PATH="$SCRIPT_DIR/target/debug/$BINARY_NAME"
while IFS= read -r line || [[ -n "$line" ]]; do
    case "$line" in
        Exec=*) printf 'Exec=%s %%F\n' "$BINARY_PATH" ;;
        *)      printf '%s\n' "$line" ;;
    esac
done < "$DESKTOP_FILE" > "$APPS_DIR/$APP_ID.desktop"
chmod 644 "$APPS_DIR/$APP_ID.desktop"
# Remove any stale splic_desktop.desktop that may have been installed before
# this script existed (it was a duplicate with the wrong StartupWMClass).
rm -f "$APPS_DIR/${BINARY_NAME}.desktop"

# --- Refresh caches ---
refresh_caches

echo ""
echo "Installation complete."
echo ""
echo "To see the Splic logo in the GNOME dock immediately, run:"
echo "  gtk-update-icon-cache -q -t -f ~/.local/share/icons/hicolor"
echo "  update-desktop-database -q ~/.local/share/applications"
echo "Then either:"
echo "  - Press Alt+F2, type 'r', press Enter  (restarts GNOME Shell on X11)"
echo "  - Or log out and log back in."
