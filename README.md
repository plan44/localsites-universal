# LocalSites-universal

## Introduction

LocalSites-universal is based on my hand-crafted, years old [LocalSites apps for macOS and iOS](https://github.com/plan44/localSites), which allow quickly accessing the web interfaces of devices in the local network which advertise via DNS-SD. This is the case for many printers in general, and in particular my P44-xx devices.

I wanted to provide this utility for Windows, Linux and Android users, too - so I asked [Craft Anything](https://getartcraft.com/apps/craft-anything): *I want the same tool for windows, android and linux. Shared codebase if possible, rust if possible.*

Craft Anything had access to the original LocalSites sources and assets.

Everything in this repo, except this first introduction in this README.md is 100% generated
via Craft Anything, using Codex as both supervisor and worker AI agents.


## How to build

Run all commands from the repository root.

### macOS

Install Apple's command-line tools (`xcode-select --install`) and Rust (`brew install rust`). Then build for the current Mac architecture:

```sh
sh packaging/macos.sh
```

Output: `artifacts/LocalSites.app` and `artifacts/LocalSites-macos-<arch>.zip`.
The bundle is ad-hoc signed; public distribution requires Developer ID signing and notarization.

### Windows x64

Install Docker with Linux containers (and x86_64 emulation on ARM hosts), then run:

```sh
docker build -f Dockerfile.windows -t localsites-windows .
mkdir -p artifacts
docker run --rm -v "$PWD/artifacts:/artifacts" localsites-windows
```

Output: `artifacts/LocalSites-0.1.0-windows-x64-setup.exe` and the matching portable ZIP. Requires Windows 10/11 x64; builds are unsigned.

For a native Windows build, install Rust and the Visual Studio C++ build tools, then run `cargo build --locked --release` in PowerShell. Output: `target/release/localsites.exe`.

### Linux

Install Docker. Build Debian 12 packages for amd64:

```sh
docker build --platform linux/amd64 -t localsites-linux-amd64 .
mkdir -p artifacts
docker run --rm --platform linux/amd64 -v "$PWD/artifacts:/artifacts" localsites-linux-amd64
```

For ARM64, replace `amd64` with `arm64` in both commands; cross-architecture builds require Docker emulation.
Output: `artifacts/localsites_0.1.0_<arch>.deb` and `artifacts/linux-<machine>/` binaries. Packages target Debian 12+, Ubuntu 24.04+, or Mint 22+ and need a StatusNotifier/AppIndicator tray host.

For a native Debian/Ubuntu build, install Rust and the development libraries, then compile:

```sh
sudo apt-get install build-essential pkg-config libgtk-3-dev libx11-dev libxi-dev libxrandr-dev libxcursor-dev libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libegl1-mesa-dev
cargo build --locked --release
```

Output: `target/release/localsites`.

### Android

Install JDK 17+, Android SDK command-line tools, `zip`, and OpenSSL. Set your SDK and JDK paths, accept SDK licenses, and install the required packages:

```sh
export ANDROID_SDK_ROOT=/absolute/path/to/android-sdk
export JAVA_HOME=/absolute/path/to/jdk
sdkmanager --licenses
sdkmanager 'platforms;android-36' 'build-tools;35.0.0' 'platform-tools'
sh android/build.sh
```

Output: `artifacts/LocalSites-0.1.0-android.apk` and its SHA-256 checksum. Requires Android 8/API 26+; one APK supports all architectures. No Gradle or NDK is needed.

The first build creates a private key in `android/.signing/`. Back it up securely and reuse it for updates. To use an existing key, set `LOCALSITES_KEYSTORE` and `LOCALSITES_PASSWORD_FILE` before building. Increase `versionCode` in `android/AndroidManifest.xml` for each update. Never commit keys or passwords.

## License

LocalSites is [MIT licensed](LICENSE). Third-party components retain their own
licenses; see [the dependency review](LICENSE-DEPENDENCIES.md) and
[third-party notices](THIRD-PARTY-NOTICES.txt).
