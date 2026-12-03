#!/bin/sh
# Build a Finder-launchable bundle for the current Mac architecture.
set -eu
cd "$(dirname "$0")/.."
[ "$(uname -s)" = Darwin ] || { echo 'Build the macOS app on macOS.' >&2; exit 1; }
./build.sh --release --locked
version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -1)
arch=$(uname -m)
bundle="$PWD/artifacts/LocalSites.app"
mkdir -p "$bundle/Contents/MacOS" "$bundle/Contents/Resources"
install -m 755 target/release/localsites "$bundle/Contents/MacOS/localsites"
# Preserve the original 128px artwork in a native icon container.
sips -s format icns assets/app-icon.png --out "$bundle/Contents/Resources/LocalSites.icns" >/dev/null
cat > "$bundle/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>localsites</string>
<key>CFBundleIdentifier</key><string>ch.plan44.localsites.universal</string>
<key>CFBundleName</key><string>LocalSites</string>
<key>CFBundleDisplayName</key><string>LocalSites</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleIconFile</key><string>LocalSites.icns</string>
<key>CFBundleShortVersionString</key><string>$version</string>
<key>CFBundleVersion</key><string>$version</string>
<key>LSUIElement</key><true/>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
plutil -lint "$bundle/Contents/Info.plist"
# Local ad-hoc signature; public distribution still needs Developer ID/notarization.
codesign --force --sign - "$bundle"
codesign --verify --deep --strict "$bundle"
ditto -c -k --sequesterRsrc --keepParent "$bundle" "artifacts/LocalSites-macos-$arch.zip"
printf 'Saved %s and artifacts/LocalSites-macos-%s.zip\n' "$bundle" "$arch"
