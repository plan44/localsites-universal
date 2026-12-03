FROM rust:1-bookworm
RUN apt-get update && apt-get install -y --no-install-recommends \
    libgtk-3-dev libx11-dev libxi-dev libxrandr-dev libxcursor-dev \
    libxkbcommon-dev libwayland-dev libegl1-mesa-dev libgl1-mesa-dri \
    xvfb xauth xdotool python3 dbus-x11 xdg-utils ca-certificates \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY Cargo.toml Cargo.lock build.rs ./
COPY vendor ./vendor
COPY src ./src
COPY assets ./assets
RUN cargo test --locked --no-default-features \
    && cargo test --locked \
    && cargo build --locked --bins
RUN cargo build --locked --release --bins
ENV LIBGL_ALWAYS_SOFTWARE=1
# winit loads this X11 keyboard library dynamically when starting the preview.
RUN apt-get update && apt-get install -y --no-install-recommends libxkbcommon-x11-0 \
    && rm -rf /var/lib/apt/lists/* && mkdir /artifacts
COPY testing/linux-tray-activation.sh ./testing/linux-tray-activation.sh
RUN dbus-run-session -- xvfb-run -a sh testing/linux-tray-activation.sh
COPY packaging ./packaging
# Headless rendering checks layout, not tray integration or browser launching.
CMD ["sh", "-ec", "arch=$(uname -m); out=/artifacts/linux-$arch; mkdir -p \"$out\"; dbus-run-session -- xvfb-run -a -s '-screen 0 1024x768x24' target/release/localsites --screenshot \"$out/screenshot.png\"; cp target/release/localsites target/release/discovery-check \"$out/\"; ldd target/release/localsites > \"$out/runtime-libraries.txt\"; cd \"$out\"; sha256sum localsites discovery-check > SHA256SUMS; cd /app; sh packaging/debian.sh /artifacts"]
