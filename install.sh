#!/bin/bash
set -e

SRC="$(cd "$(dirname "$0")" && pwd)"

echo "=== Removing old files ==="
rm -f /usr/bin/proxy-bridge-manager-gtk3
rm -f /usr/bin/proxy-bridge-manager-gtk4
rm -f /usr/share/applications/proxy-bridge-manager.desktop
rm -f /usr/share/applications/proxy-bridge-manager-gtk4.desktop
rm -f /usr/share/applications/com.proxy-bridge-manager.desktop
rm -f /usr/share/applications/com.proxy-bridge-manager.gtk3.desktop

echo "=== Installing binaries ==="
HAS_GTK3=false
HAS_GTK4=false

if [ -f "$SRC/target/release/proxy-bridge-manager-gtk3" ]; then
    install -m 755 "$SRC/target/release/proxy-bridge-manager-gtk3" /usr/bin/
    HAS_GTK3=true
    echo "  Installed proxy-bridge-manager-gtk3"
else
    echo "  Skipped proxy-bridge-manager-gtk3 (not found, run: cargo build --release -p gui-gtk3)"
fi

if [ -f "$SRC/target/release/proxy-bridge-manager-gtk4" ]; then
    install -m 755 "$SRC/target/release/proxy-bridge-manager-gtk4" /usr/bin/
    HAS_GTK4=true
    echo "  Installed proxy-bridge-manager-gtk4"
else
    echo "  Skipped proxy-bridge-manager-gtk4 (not found, run: cargo build --release -p gui-gtk4)"
fi

if ! $HAS_GTK3 && ! $HAS_GTK4; then
    echo "Error: No binaries found. Please build at least one version first:" >&2
    echo "  cargo build --release -p gui-gtk3   # for GTK3 (Ubuntu 20.04+)" >&2
    echo "  cargo build --release -p gui-gtk4   # for GTK4 (Ubuntu 22.04+)" >&2
    exit 1
fi

echo "=== Installing helper script ==="
install -m 755 -d /usr/lib/proxy-bridge-manager
install -m 755 "$SRC/debian/proxy-helper.sh" /usr/lib/proxy-bridge-manager/

echo "=== Installing polkit policy ==="
install -m 644 "$SRC/debian/com.proxy-bridge-manager.policy" /usr/share/polkit-1/actions/

echo "=== Installing icon ==="
install -m 755 -d /usr/share/icons/hicolor/scalable/apps
install -m 644 "$SRC/icons/proxy-bridge-manager.svg" /usr/share/icons/hicolor/scalable/apps/
gtk-update-icon-cache -f /usr/share/icons/hicolor/ 2>/dev/null || true

echo "=== Installing desktop files ==="
if $HAS_GTK3; then
    install -m 644 "$SRC/debian/com.proxy-bridge-manager.gtk3.desktop" /usr/share/applications/
fi
if $HAS_GTK4; then
    install -m 644 "$SRC/debian/com.proxy-bridge-manager.desktop" /usr/share/applications/
fi

echo "=== Refreshing desktop database ==="
update-desktop-database /usr/share/applications/ 2>/dev/null || true

echo "=== Done ==="
echo "Installed files:"
ls -la /usr/bin/proxy-bridge-manager-* 2>/dev/null || true
ls -la /usr/share/applications/com.proxy-bridge-manager* 2>/dev/null || true
ls -la /usr/share/icons/hicolor/scalable/apps/proxy-bridge-manager.svg
ls -la /usr/lib/proxy-bridge-manager/proxy-helper.sh
