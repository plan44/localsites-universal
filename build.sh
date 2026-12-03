#!/bin/sh
# Find Rust even when a desktop launcher supplies a minimal PATH.
set -eu
cd "$(dirname "$0")"
if ! command -v cargo >/dev/null 2>&1; then
    for toolchain in "$HOME/.cargo/bin" /opt/homebrew/bin /usr/local/bin; do
        if [ -x "$toolchain/cargo" ]; then
            PATH="$toolchain:$PATH"
            export PATH
            break
        fi
    done
fi
if ! command -v cargo >/dev/null 2>&1; then
    echo "Rust is required to build LocalSites. Install it with: brew install rust" >&2
    exit 127
fi
exec cargo build "$@"
