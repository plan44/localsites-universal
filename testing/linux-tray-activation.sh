#!/bin/sh
# Run inside dbus-run-session and xvfb-run with a compiled Linux binary.
set -eu
binary=${1:-target/release/localsites}
"$binary" &
tray_pid=$!
trap 'kill "$tray_pid" 2>/dev/null || true' EXIT
attempt=0
while [ "$attempt" -lt 30 ]; do
    name=$(gdbus call --session --dest org.freedesktop.DBus \
        --object-path /org/freedesktop/DBus --method org.freedesktop.DBus.ListNames \
        | tr "'" '\n' | sed -n '/^org.kde.StatusNotifierItem/p' | head -1)
    [ -z "$name" ] || break
    attempt=$((attempt + 1))
    sleep 0.1
done
[ -n "$name" ] || { echo 'Tray did not register' >&2; exit 1; }
property=$(gdbus call --session --dest "$name" --object-path /StatusNotifierItem \
    --method org.freedesktop.DBus.Properties.Get org.kde.StatusNotifierItem ItemIsMenu)
printf 'ItemIsMenu: %s\n' "$property"
[ "$property" = '(<false>,)' ] || { echo 'ksni would suppress Activate' >&2; exit 1; }
menu=$(gdbus call --session --dest "$name" --object-path /StatusNotifierItem \
    --method org.freedesktop.DBus.Properties.Get org.kde.StatusNotifierItem Menu)
printf 'Menu: %s\n' "$menu"
gdbus call --session --dest "$name" --object-path /MenuBar \
    --method com.canonical.dbusmenu.GetLayout -- 0 -1 '[]' > /tmp/localsites-menu-layout.txt
grep -q 'Quit LocalSites' /tmp/localsites-menu-layout.txt
# Exercise the actual activation callback, not just its advertised property.
gdbus call --session --dest "$name" --object-path /StatusNotifierItem \
    --method org.kde.StatusNotifierItem.Activate 100 100
attempt=0
while [ "$attempt" -lt 50 ]; do
    popup=$(xdotool search --name '^LocalSites$' 2>/dev/null | head -1 || true)
    [ -z "$popup" ] || break
    attempt=$((attempt + 1))
    sleep 0.1
done
[ -n "$popup" ] || { echo 'Primary click did not create a popup' >&2; exit 1; }
xdotool key --window "$popup" Escape
# The native About item must be enabled (it used to be a disabled predefined item).
python3 - <<'CHECK'
import re
text = open('/tmp/localsites-menu-layout.txt').read()
items = re.findall(r"\(\d+, \{[^}]+\}", text)
about = next(item for item in items if 'About LocalSites' in item)
# DBusMenu omits properties that equal their defaults; enabled defaults to true.
assert "'enabled': <false>" not in about, about
assert 'Open in browser' in text and 'Chromium' in text
CHECK
printf 'Actual primary-click popup, enabled About and browser menu passed.\n'
