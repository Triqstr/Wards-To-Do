#!/bin/sh
# Copies a built Ward's To Do into the system folders. install.sh runs this with
# the password prompt (pkexec), or with sudo in a terminal.
set -e
SRC="$1"
[ -x "$SRC/src-tauri/target/release/wards-to-do" ] || { echo "No built Ward's To Do in $SRC" >&2; exit 1; }
PREFIX=/usr/local

install -Dm755 "$SRC/src-tauri/target/release/wards-to-do" "$PREFIX/bin/wards-to-do"
install -Dm644 "$SRC/src-tauri/icons/32x32.png"   "$PREFIX/share/icons/hicolor/32x32/apps/wards-to-do.png"
install -Dm644 "$SRC/src-tauri/icons/128x128.png" "$PREFIX/share/icons/hicolor/128x128/apps/wards-to-do.png"
install -Dm644 "$SRC/src-tauri/icons/icon.png"    "$PREFIX/share/icons/hicolor/512x512/apps/wards-to-do.png"
mkdir -p "$PREFIX/share/applications"

# Tidy away the program from when it was called "Do It". The list isn't touched.
rm -f "$PREFIX/bin/do-it" "$PREFIX/share/applications/do-it.desktop" \
      "$PREFIX/share/icons/hicolor/32x32/apps/do-it.png" \
      "$PREFIX/share/icons/hicolor/128x128/apps/do-it.png" \
      "$PREFIX/share/icons/hicolor/512x512/apps/do-it.png"

cat > "$PREFIX/share/applications/wards-to-do.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=Ward's To Do
Comment=A journal-style to-do list that lives in your tray
Exec=$PREFIX/bin/wards-to-do
Icon=wards-to-do
Terminal=false
Categories=Utility;
DESKTOP
gtk-update-icon-cache -q -t "$PREFIX/share/icons/hicolor" 2>/dev/null || true
update-desktop-database -q "$PREFIX/share/applications" 2>/dev/null || true
