#!/bin/sh
# Remove Ward's To Do. Your list is kept unless you add --delete-list.
pkill -x wards-to-do 2>/dev/null || true
pkill -x do-it 2>/dev/null || true # its name before 1.5.0
echo "Asking for your password to remove Ward's To Do..."
for NAME in wards-to-do do-it; do
  sudo rm -f "/usr/local/bin/$NAME" "/usr/local/share/applications/$NAME.desktop" \
    "/usr/local/share/icons/hicolor/32x32/apps/$NAME.png" \
    "/usr/local/share/icons/hicolor/128x128/apps/$NAME.png" \
    "/usr/local/share/icons/hicolor/512x512/apps/$NAME.png"
  rm -f "$HOME/.local/bin/$NAME" \
    "$HOME/.local/share/applications/$NAME.desktop" \
    "${XDG_CONFIG_HOME:-$HOME/.config}/autostart/$NAME.desktop" \
    "$HOME/.local/share/icons/hicolor/32x32/apps/$NAME.png" \
    "$HOME/.local/share/icons/hicolor/128x128/apps/$NAME.png" \
    "$HOME/.local/share/icons/hicolor/512x512/apps/$NAME.png"
done
if [ "$1" = "--delete-list" ]; then
  rm -rf "${XDG_DATA_HOME:-$HOME/.local/share}/io.github.triqstr.doit"
  echo "Ward's To Do and your list are removed."
else
  echo "Ward's To Do is removed. Your list is still in ~/.local/share/io.github.triqstr.doit"
fi
