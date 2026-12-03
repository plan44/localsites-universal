#!/bin/sh
# Runs in Docker; Windows installation and runtime checks are manual.
set -eu
cd /app
out=${1:-/artifacts}
# NSIS uses this fixed container output directory.
[ "$out" = /artifacts ]
bundle="$out/windows-x86_64"
mkdir -p "$bundle"
cp target/x86_64-pc-windows-gnu/release/localsites.exe target/x86_64-pc-windows-gnu/release/discovery-check.exe "$bundle/"
for exe in localsites discovery-check; do
    x86_64-w64-mingw32-objdump -p "$bundle/$exe.exe" > "$bundle/$exe-pe-full.txt"
    sed -n '/file format/p; /Subsystem/p; /DLL Name:/p' "$bundle/$exe-pe-full.txt" > "$bundle/$exe-pe.txt"
    rm "$bundle/$exe-pe-full.txt"
    # Fail on unbundled MinGW runtimes instead of silently shipping a broken app.
    if sed -n 's/.*DLL Name: //p' "$bundle/$exe-pe.txt" | grep -Ei 'libgcc|libstdc|libwinpthread'; then
        echo "Unexpected MinGW runtime DLL; bundle it or fix static linkage." >&2
        exit 1
    fi
done
cat > "$bundle/README.txt" <<'NOTES'
LocalSites 0.1.0 - Windows x64
Minimum: Windows 10 (64-bit). Windows 11 is also supported.
Windows 7, 8 and 8.1 are not supported, including with this portable ZIP.
On Windows 7, a missing ProcessPrng entry point in bcryptprimitives.dll means
the OS is too old for this build. Use Windows 10/11 x64; do not replace DLLs.

Run localsites.exe, then click the LocalSites icon in the system tray (it may
be under the hidden-icons arrow). Select a website to open the default browser.
About and Quit are in the tray menu. No Bonjour or Rust install is needed.
Allow private-network access if Windows Firewall prompts on your trusted LAN.
Quit LocalSites before reinstalling or uninstalling.

The setup installer installs for the current user and adds Start menu entries;
remove it using Windows Installed apps. The ZIP can be extracted and run directly.
These files are unsigned. Target: Windows 10/11 x64.
For discovery diagnostics in PowerShell:
  .\discovery-check.exe --seconds 15 --expect 'Your advertised website name'
Original icons copyright plan44.
NOTES
(cd "$bundle" && sha256sum localsites.exe discovery-check.exe > SHA256SUMS)
makensis -WX packaging/windows.nsi
rm -f "$out/LocalSites-0.1.0-windows-x64.zip"
(cd "$out" && zip -r LocalSites-0.1.0-windows-x64.zip windows-x86_64 && \
    sha256sum LocalSites-0.1.0-windows-x64-setup.exe LocalSites-0.1.0-windows-x64.zip > windows-SHA256SUMS)
