#!/bin/sh
# Run inside the matching Debian build container after compiling release binaries.
set -eu
cd "$(dirname "$0")/.."
out=${1:-/artifacts}
mkdir -p "$out"
out=$(cd "$out" && pwd)
arch=$(dpkg --print-architecture)
case "$arch" in arm64|amd64) ;; *) echo "Unsupported architecture: $arch" >&2; exit 1;; esac
version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -1)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT HUP INT TERM
root="$work/package"
mkdir -p "$root/DEBIAN" "$root/usr/bin" "$root/usr/share/applications" "$root/usr/share/icons/hicolor/128x128/apps" "$work/debian"
install -m 755 target/release/localsites "$root/usr/bin/localsites"
install -m 644 assets/app-icon.png "$root/usr/share/icons/hicolor/128x128/apps/localsites.png"
cat > "$root/usr/share/applications/localsites.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=LocalSites
Comment=Browse websites advertised on your local network
Exec=localsites
Icon=localsites
Terminal=false
Categories=Network;Utility;
StartupNotify=false
StartupWMClass=localsites
DESKTOP
cat > "$work/debian/control" <<CONTROL
Source: localsites
Section: net
Priority: optional
Maintainer: plan44 <info@plan44.ch>

Package: localsites
Architecture: any
Description: Browse local network websites from the system tray
CONTROL
# Resolve actual ELF dependencies rather than guessing architecture-specific libraries.
deps=$(cd "$work" && dpkg-shlibdeps -O -e"$root/usr/bin/localsites" | sed -n 's/^shlibs:Depends=//p')
[ -n "$deps" ]
cat > "$root/DEBIAN/control" <<CONTROL
Package: localsites
Version: $version
Architecture: $arch
Section: net
Priority: optional
Maintainer: plan44 <info@plan44.ch>
Installed-Size: $(du -sk "$root/usr" | cut -f1)
Depends: $deps, libxkbcommon0, libxkbcommon-x11-0, libwayland-client0, libegl1, libgl1, libxcursor1, libxi6, libxrandr2, xdg-utils
Recommends: libgl1-mesa-dri
Homepage: https://github.com/plan44/localSites
Description: Browse local network websites from the system tray
 Finds HTTP and HTTPS DNS-SD services without an Avahi daemon.
 Requires a desktop panel with StatusNotifier/AppIndicator support.
CONTROL
file="$out/localsites_${version}_${arch}.deb"
dpkg-deb --root-owner-group --build "$root" "$file"
dpkg-deb --info "$file"
dpkg-deb --contents "$file"
# Exercise real install, launch and removal in the disposable container.
dpkg -i "$file"
command -v localsites
localsites --help
dbus-run-session -- xvfb-run -a -s '-screen 0 1024x768x24' /usr/bin/localsites --screenshot "$out/debian-$arch.png"
dpkg -r localsites
(cd "$out" && sha256sum "$(basename "$file")" > "$(basename "$file").sha256")
