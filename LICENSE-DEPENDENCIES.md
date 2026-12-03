# Dependency license review

Reviewed 3 December 2026 against Cargo.lock (SHA-256: `e9dcdc6ce01c4396198ca0ffd39817c89509c93cb9ae9efe470bd6d411efd660`).

LocalSites code and the original plan44 artwork are distributed under MIT.
The original project declares MIT in its [README](https://github.com/plan44/localSites#license);
the owner also authorized reuse of the original artwork. Third-party code and fonts
retain their own licenses, as reproduced in THIRD-PARTY-NOTICES.txt and the vendored
tray-icon license files. The root LICENSE does not relicense those components.

## Result

No incompatible license was found in the 355 third-party packages in the union of
Cargo's locked, platform-filtered dependency metadata for macOS ARM64, Linux ARM64,
and Windows x64. This is a conservative inventory: Cargo metadata also lists some
resolved optional dependencies which are not linked into the release executable.
The Linux x64 source dependency licenses are the same as Linux ARM64. The Android
APK uses only this project's Java code, plan44 artwork, and Android framework APIs;
it does not bundle these Rust dependencies, egui fonts, or a third-party Java SDK.

- eframe/egui, image, mdns-sd, webbrowser, and the patched tray-icon offer MIT or
  Apache-2.0; MIT may be selected where offered.
- winit and several rendering/build dependencies require Apache-2.0. This permits
  an MIT application while preserving their license, attribution, and any NOTICE
  text. The tray patch remains documented in vendor/tray-icon/LOCALSITES-PATCH.md.
- Other dependency licenses include BSD, ISC, Zlib, BSL-1.0, Unicode-3.0, CC0,
  and Unlicense. Their notices are retained; none requires LocalSites source to
  be licensed under copyleft terms.
- egui's unmodified default fonts have separate terms: Ubuntu Font Licence 1.0,
  SIL OFL 1.1 (Noto Emoji), MIT (emoji-icon-font), and MIT/Bitstream Vera/public
  domain attribution (Hack). These allow bundling in this MIT application, but
  the fonts retain their own licenses and reserved-name restrictions. Font
  copyright metadata and supplied license texts are in THIRD-PARTY-NOTICES.txt.
- Linux system libraries are installed separately through package dependencies,
  not copied into the source tree or application package. Their own licenses
  still apply; this MIT grant does not cover the OS, Rust/Android toolchains,
  Docker images, or installer/build tools.

Redistributions must preserve the MIT notice and applicable third-party notices.
Recheck this inventory when Cargo.lock, vendored sources, or assets change.
The review covers the current desktop targets and native Java Android app,
not unused WebAssembly, Rust Android, or other target graphs in Cargo.lock.

Sources: shipped crate manifests/license files and their revision-pinned upstream
license files; [Apache 2.0 section 4](https://www.apache.org/licenses/LICENSE-2.0),
[OFL 1.1](https://openfontlicense.org/open-font-license-official-text/), and
[Ubuntu Font Licence](https://ubuntu.com/legal/font-licence).

## Locked dependency inventory

| Package | Version | Declared license expression | Target metadata |
| --- | --- | --- | --- |
| ab_glyph | 0.2.32 | Apache-2.0 | mac, linux, windows |
| ab_glyph_rasterizer | 0.1.10 | Apache-2.0 | mac, linux, windows |
| accesskit | 0.17.1 | MIT OR Apache-2.0 | mac, linux, windows |
| accesskit_atspi_common | 0.10.1 | MIT OR Apache-2.0 | linux |
| accesskit_consumer | 0.26.0 | MIT OR Apache-2.0 | mac, linux, windows |
| accesskit_macos | 0.18.1 | MIT OR Apache-2.0 | mac |
| accesskit_unix | 0.13.1 | MIT OR Apache-2.0 | linux |
| accesskit_windows | 0.24.1 | MIT OR Apache-2.0 | windows |
| accesskit_winit | 0.23.1 | Apache-2.0 | mac, linux, windows |
| adler2 | 2.0.1 | 0BSD OR MIT OR Apache-2.0 | mac, linux, windows |
| ahash | 0.8.15 | MIT OR Apache-2.0 | mac, linux, windows |
| arboard | 3.7.0 | MIT OR Apache-2.0 | mac, linux, windows |
| arc-swap | 1.9.5 | MIT OR Apache-2.0 | linux |
| arrayref | 0.3.9 | BSD-2-Clause | linux |
| arrayvec | 0.7.9 | MIT OR Apache-2.0 | mac, linux, windows |
| as-raw-xcb-connection | 1.0.1 | MIT OR Apache-2.0 | linux |
| ash | 0.38.0+1.3.281 | MIT OR Apache-2.0 | mac, linux, windows |
| async-broadcast | 0.7.2 | MIT OR Apache-2.0 | linux |
| async-channel | 2.5.0 | Apache-2.0 OR MIT | linux |
| async-executor | 1.14.1 | Apache-2.0 OR MIT | linux |
| async-fs | 2.2.0 | Apache-2.0 OR MIT | linux |
| async-io | 2.6.0 | Apache-2.0 OR MIT | linux |
| async-lock | 3.5.0 | Apache-2.0 OR MIT | linux |
| async-process | 2.5.0 | Apache-2.0 OR MIT | linux |
| async-recursion | 1.2.0 | MIT OR Apache-2.0 | linux |
| async-signal | 0.2.14 | Apache-2.0 OR MIT | linux |
| async-task | 4.7.1 | Apache-2.0 OR MIT | linux |
| async-trait | 0.1.92 | MIT OR Apache-2.0 | linux |
| atomic-waker | 1.1.2 | Apache-2.0 OR MIT | linux |
| atspi | 0.22.0 | Apache-2.0 OR MIT | linux |
| atspi-common | 0.6.0 | Apache-2.0 OR MIT | linux |
| atspi-connection | 0.6.0 | Apache-2.0 OR MIT | linux |
| atspi-proxies | 0.6.0 | Apache-2.0 OR MIT | linux |
| autocfg | 1.5.1 | Apache-2.0 OR MIT | mac, linux, windows |
| bit-set | 0.8.0 | Apache-2.0 OR MIT | mac, linux, windows |
| bit-vec | 0.8.0 | Apache-2.0 OR MIT | mac, linux, windows |
| bitflags | 1.3.2 | MIT/Apache-2.0 | mac |
| bitflags | 2.13.2 | MIT OR Apache-2.0 | mac, linux, windows |
| block | 0.1.6 | MIT | mac |
| block-buffer | 0.10.4 | MIT OR Apache-2.0 | linux |
| block2 | 0.5.1 | MIT | mac |
| block2 | 0.6.2 | MIT | mac |
| blocking | 1.7.0 | Apache-2.0 OR MIT | linux |
| bytemuck | 1.25.2 | Zlib OR Apache-2.0 OR MIT | mac, linux, windows |
| bytemuck_derive | 1.12.1 | Zlib OR Apache-2.0 OR MIT | mac, linux, windows |
| byteorder-lite | 0.1.0 | Unlicense OR MIT | mac, linux, windows |
| calloop | 0.13.0 | MIT | linux |
| calloop | 0.14.5 | MIT | linux |
| calloop-wayland-source | 0.3.0 | MIT | linux |
| calloop-wayland-source | 0.4.1 | MIT | linux |
| cc | 1.12.0 | MIT OR Apache-2.0 | linux |
| cfg-if | 1.0.5 | MIT OR Apache-2.0 | mac, linux, windows |
| cfg_aliases | 0.2.2 | MIT | mac, linux, windows |
| cgl | 0.3.2 | MIT / Apache-2.0 | mac |
| clipboard-win | 5.4.3 | BSL-1.0 | windows |
| codespan-reporting | 0.11.1 | Apache-2.0 | mac, linux, windows |
| concurrent-queue | 2.5.0 | Apache-2.0 OR MIT | linux |
| core-foundation | 0.9.4 | MIT OR Apache-2.0 | mac |
| core-foundation-sys | 0.8.7 | MIT OR Apache-2.0 | mac |
| core-graphics | 0.23.2 | MIT OR Apache-2.0 | mac |
| core-graphics-types | 0.1.3 | MIT OR Apache-2.0 | mac |
| cpufeatures | 0.2.17 | MIT OR Apache-2.0 | linux |
| crc32fast | 1.5.6 | MIT OR Apache-2.0 | mac, linux, windows |
| crossbeam-channel | 0.5.17 | MIT OR Apache-2.0 | mac, linux, windows |
| crossbeam-queue | 0.3.14 | MIT OR Apache-2.0 | linux |
| crossbeam-utils | 0.8.23 | MIT OR Apache-2.0 | mac, linux, windows |
| crypto-common | 0.1.7 | MIT OR Apache-2.0 | linux |
| cursor-icon | 1.2.0 | MIT OR Apache-2.0 OR Zlib | mac, linux, windows |
| digest | 0.10.7 | MIT OR Apache-2.0 | linux |
| dispatch | 0.2.0 | MIT | mac |
| dispatch2 | 0.3.1 | Zlib OR Apache-2.0 OR MIT | mac |
| displaydoc | 0.2.7 | MIT OR Apache-2.0 | mac, linux, windows |
| dlib | 0.5.3 | MIT | linux |
| document-features | 0.2.12 | MIT OR Apache-2.0 | mac, linux, windows |
| downcast-rs | 1.2.1 | MIT/Apache-2.0 | linux |
| dpi | 0.1.2 | Apache-2.0 AND MIT | mac, linux, windows |
| ecolor | 0.31.1 | MIT OR Apache-2.0 | mac, linux, windows |
| eframe | 0.31.1 | MIT OR Apache-2.0 | mac, linux, windows |
| egui | 0.31.1 | MIT OR Apache-2.0 | mac, linux, windows |
| egui-wgpu | 0.31.1 | MIT OR Apache-2.0 | mac, linux, windows |
| egui-winit | 0.31.1 | MIT OR Apache-2.0 | mac, linux, windows |
| egui_glow | 0.31.1 | MIT OR Apache-2.0 | mac, linux, windows |
| emath | 0.31.1 | MIT OR Apache-2.0 | mac, linux, windows |
| endi | 1.1.1 | MIT | linux |
| enumflags2 | 0.7.12 | MIT OR Apache-2.0 | linux |
| enumflags2_derive | 0.7.12 | MIT OR Apache-2.0 | linux |
| epaint | 0.31.1 | MIT OR Apache-2.0 | mac, linux, windows |
| epaint_default_fonts | 0.31.1 | (MIT OR Apache-2.0) AND OFL-1.1 AND Ubuntu-font-1.0 | mac, linux, windows |
| equivalent | 1.0.3 | Apache-2.0 OR MIT | mac, linux, windows |
| errno | 0.3.15 | MIT OR Apache-2.0 | linux |
| error-code | 3.4.0 | BSL-1.0 | windows |
| event-listener | 5.4.2 | Apache-2.0 OR MIT | linux |
| event-listener-strategy | 0.5.4 | Apache-2.0 OR MIT | linux |
| fastrand | 2.5.0 | Apache-2.0 OR MIT | mac, linux, windows |
| fax | 0.2.7 | MIT | mac, linux, windows |
| fdeflate | 0.3.7 | MIT OR Apache-2.0 | mac, linux, windows |
| find-msvc-tools | 0.1.16 | MIT OR Apache-2.0 | linux |
| flate2 | 1.1.11 | MIT OR Apache-2.0 | mac, linux, windows |
| flume | 0.12.0 | Apache-2.0/MIT | mac, linux, windows |
| foldhash | 0.1.5 | Zlib | mac, linux, windows |
| foreign-types | 0.5.0 | MIT/Apache-2.0 | mac |
| foreign-types-macros | 0.2.4 | MIT/Apache-2.0 | mac |
| foreign-types-shared | 0.3.1 | MIT/Apache-2.0 | mac |
| form_urlencoded | 1.2.3 | MIT OR Apache-2.0 | mac, linux, windows |
| futures-channel | 0.3.34 | MIT OR Apache-2.0 | linux |
| futures-core | 0.3.34 | MIT OR Apache-2.0 | mac, linux, windows |
| futures-io | 0.3.34 | MIT OR Apache-2.0 | linux |
| futures-lite | 2.6.1 | Apache-2.0 OR MIT | linux |
| futures-macro | 0.3.34 | MIT OR Apache-2.0 | linux |
| futures-sink | 0.3.34 | MIT OR Apache-2.0 | mac, linux, windows |
| futures-task | 0.3.34 | MIT OR Apache-2.0 | linux |
| futures-util | 0.3.34 | MIT OR Apache-2.0 | linux |
| generic-array | 0.14.7 | MIT | linux |
| gethostname | 1.1.0 | Apache-2.0 | linux |
| getrandom | 0.2.17 | MIT OR Apache-2.0 | linux |
| getrandom | 0.4.3 | MIT OR Apache-2.0 | mac, linux, windows |
| gl_generator | 0.14.0 | Apache-2.0 | linux, windows |
| glow | 0.16.0 | MIT OR Apache-2.0 OR Zlib | mac, linux, windows |
| glutin | 0.32.3 | Apache-2.0 | mac, linux, windows |
| glutin-winit | 0.5.0 | MIT | mac, linux, windows |
| glutin_egl_sys | 0.7.1 | Apache-2.0 | linux, windows |
| glutin_glx_sys | 0.6.1 | Apache-2.0 | linux |
| glutin_wgl_sys | 0.6.1 | Apache-2.0 | windows |
| gpu-alloc | 0.6.2 | MIT OR Apache-2.0 | mac, linux, windows |
| gpu-alloc-types | 0.3.1 | MIT OR Apache-2.0 | mac, linux, windows |
| gpu-descriptor | 0.3.2 | MIT OR Apache-2.0 | mac, linux, windows |
| gpu-descriptor-types | 0.2.0 | MIT OR Apache-2.0 | mac, linux, windows |
| half | 2.7.1 | MIT OR Apache-2.0 | mac, linux, windows |
| hashbrown | 0.15.5 | MIT OR Apache-2.0 | mac, linux, windows |
| hashbrown | 0.17.2 | MIT OR Apache-2.0 | mac, linux, windows |
| heck | 0.5.0 | MIT OR Apache-2.0 | mac, linux, windows |
| hex | 0.4.3 | MIT OR Apache-2.0 | linux |
| hexf-parse | 0.2.1 | CC0-1.0 | mac, linux, windows |
| icu_collections | 2.4.0 | Unicode-3.0 | mac, linux, windows |
| icu_locale_core | 2.4.0 | Unicode-3.0 | mac, linux, windows |
| icu_normalizer | 2.4.0 | Unicode-3.0 | mac, linux, windows |
| icu_normalizer_data | 2.4.0 | Unicode-3.0 | mac, linux, windows |
| icu_properties | 2.4.0 | Unicode-3.0 | mac, linux, windows |
| icu_properties_data | 2.4.0 | Unicode-3.0 | mac, linux, windows |
| icu_provider | 2.4.0 | Unicode-3.0 | mac, linux, windows |
| idna | 1.1.0 | MIT OR Apache-2.0 | mac, linux, windows |
| idna_adapter | 1.2.2 | Apache-2.0 OR MIT | mac, linux, windows |
| if-addrs | 0.15.0 | MIT OR BSD-3-Clause | mac, linux, windows |
| image | 0.25.10 | MIT OR Apache-2.0 | mac, linux, windows |
| immutable-chunkmap | 2.1.5 | Apache-2.0 OR MIT | mac, linux, windows |
| indexmap | 2.14.2 | Apache-2.0 OR MIT | mac, linux, windows |
| jobserver | 0.1.35 | MIT OR Apache-2.0 | linux |
| keyboard-types | 0.8.3 | MIT OR Apache-2.0 | mac, linux, windows |
| khronos-egl | 6.0.0 | MIT/Apache-2.0 | mac, linux, windows |
| khronos_api | 3.1.0 | Apache-2.0 | linux, windows |
| ksni | 0.3.8 | Unlicense | linux |
| libc | 0.2.191 | MIT OR Apache-2.0 | mac, linux, windows |
| libloading | 0.8.9 | ISC | mac, linux, windows |
| linux-raw-sys | 0.12.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | linux |
| linux-raw-sys | 0.4.15 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | linux |
| litemap | 0.8.3 | Unicode-3.0 | mac, linux, windows |
| litrs | 1.1.0 | MIT OR Apache-2.0 | mac, linux, windows |
| lock_api | 0.4.14 | MIT OR Apache-2.0 | mac, linux, windows |
| log | 0.4.35 | MIT OR Apache-2.0 | mac, linux, windows |
| malloc_buf | 0.0.6 | MIT | mac |
| mdns-sd | 0.22.0 | Apache-2.0 OR MIT | mac, linux, windows |
| memchr | 2.8.3 | Unlicense OR MIT | linux |
| memmap2 | 0.9.12 | MIT OR Apache-2.0 | linux |
| memoffset | 0.9.1 | MIT | mac, linux, windows |
| metal | 0.31.0 | MIT OR Apache-2.0 | mac |
| miniz_oxide | 0.8.9 | MIT OR Zlib OR Apache-2.0 | mac, linux, windows |
| miniz_oxide | 0.9.1 | MIT OR Zlib OR Apache-2.0 | mac, linux, windows |
| mio | 1.2.5 | MIT | mac, linux, windows |
| moxcms | 0.8.1 | BSD-3-Clause OR Apache-2.0 | mac, linux, windows |
| muda | 0.22.0 | Apache-2.0 OR MIT | mac, linux, windows |
| naga | 24.0.0 | MIT OR Apache-2.0 | mac, linux, windows |
| nix | 0.29.0 | MIT | linux |
| nohash-hasher | 0.2.0 | Apache-2.0 OR MIT | mac, linux, windows |
| num-traits | 0.2.19 | MIT OR Apache-2.0 | mac, linux, windows |
| objc | 0.2.7 | MIT | mac |
| objc-sys | 0.3.5 | MIT | mac |
| objc2 | 0.5.3 | MIT | mac |
| objc2 | 0.6.5 | MIT | mac |
| objc2-app-kit | 0.2.2 | MIT | mac |
| objc2-app-kit | 0.3.2 | Zlib OR Apache-2.0 OR MIT | mac |
| objc2-core-data | 0.2.2 | MIT | mac |
| objc2-core-foundation | 0.3.2 | Zlib OR Apache-2.0 OR MIT | mac |
| objc2-core-graphics | 0.3.2 | Zlib OR Apache-2.0 OR MIT | mac |
| objc2-core-image | 0.2.2 | MIT | mac |
| objc2-encode | 4.1.0 | MIT | mac |
| objc2-foundation | 0.2.2 | MIT | mac |
| objc2-foundation | 0.3.2 | MIT | mac |
| objc2-io-surface | 0.3.2 | Zlib OR Apache-2.0 OR MIT | mac |
| objc2-metal | 0.2.2 | MIT | mac |
| objc2-quartz-core | 0.2.2 | MIT | mac |
| once_cell | 1.21.4 | MIT OR Apache-2.0 | mac, linux, windows |
| ordered-float | 4.6.0 | MIT | mac, linux, windows |
| ordered-stream | 0.2.0 | MIT OR Apache-2.0 | linux |
| owned_ttf_parser | 0.25.1 | Apache-2.0 | mac, linux, windows |
| parking | 2.2.1 | Apache-2.0 OR MIT | linux |
| parking_lot | 0.12.5 | MIT OR Apache-2.0 | mac, linux, windows |
| parking_lot_core | 0.9.12 | MIT OR Apache-2.0 | mac, linux, windows |
| paste | 1.0.15 | MIT OR Apache-2.0 | mac, windows |
| pastey | 0.2.3 | MIT OR Apache-2.0 | linux |
| percent-encoding | 2.3.2 | MIT OR Apache-2.0 | mac, linux, windows |
| pin-project-lite | 0.2.18 | Apache-2.0 OR MIT | mac, linux, windows |
| piper | 0.2.5 | MIT OR Apache-2.0 | linux |
| pkg-config | 0.3.34 | MIT OR Apache-2.0 | mac, linux, windows |
| png | 0.18.1 | MIT OR Apache-2.0 | mac, linux, windows |
| polling | 3.11.0 | Apache-2.0 OR MIT | linux |
| potential_utf | 0.1.6 | Unicode-3.0 | mac, linux, windows |
| ppv-lite86 | 0.2.21 | MIT OR Apache-2.0 | linux |
| proc-macro-crate | 3.5.0 | MIT OR Apache-2.0 | linux |
| proc-macro2 | 1.0.107 | MIT OR Apache-2.0 | mac, linux, windows |
| profiling | 1.0.18 | MIT OR Apache-2.0 | mac, linux, windows |
| pxfm | 0.1.30 | BSD-3-Clause OR Apache-2.0 | mac, linux, windows |
| quick-error | 2.0.1 | MIT/Apache-2.0 | mac, linux, windows |
| quick-xml | 0.30.0 | MIT | linux |
| quick-xml | 0.41.0 | MIT | linux |
| quote | 1.0.47 | MIT OR Apache-2.0 | mac, linux, windows |
| rand | 0.8.8 | MIT OR Apache-2.0 | linux |
| rand_chacha | 0.3.1 | MIT OR Apache-2.0 | linux |
| rand_core | 0.6.4 | MIT OR Apache-2.0 | linux |
| raw-window-handle | 0.6.2 | MIT OR Apache-2.0 OR Zlib | mac, linux, windows |
| renderdoc-sys | 1.1.0 | MIT OR Apache-2.0 | mac, linux, windows |
| rustc-hash | 1.1.0 | Apache-2.0/MIT | mac, linux, windows |
| rustc-hash | 2.1.3 | Apache-2.0 OR MIT | mac, linux, windows |
| rustix | 0.38.44 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | linux |
| rustix | 1.1.6 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | linux |
| rustversion | 1.0.23 | MIT OR Apache-2.0 | mac, linux, windows |
| scoped-tls | 1.0.1 | MIT/Apache-2.0 | linux |
| scopeguard | 1.2.0 | MIT OR Apache-2.0 | mac, linux, windows |
| sctk-adwaita | 0.10.1 | MIT | linux |
| serde | 1.0.229 | MIT OR Apache-2.0 | mac, linux, windows |
| serde_core | 1.0.229 | MIT OR Apache-2.0 | mac, linux, windows |
| serde_derive | 1.0.229 | MIT OR Apache-2.0 | mac, linux, windows |
| serde_repr | 0.1.21 | MIT OR Apache-2.0 | linux |
| sha1 | 0.10.7 | MIT OR Apache-2.0 | linux |
| shlex | 2.0.1 | MIT OR Apache-2.0 | linux |
| signal-hook-registry | 1.4.8 | MIT OR Apache-2.0 | linux |
| simd-adler32 | 0.3.10 | MIT | mac, linux, windows |
| slab | 0.4.12 | MIT | linux |
| smallvec | 1.16.6 | MIT OR Apache-2.0 | mac, linux, windows |
| smithay-client-toolkit | 0.19.2 | MIT | linux |
| smithay-client-toolkit | 0.20.0 | MIT | linux |
| smithay-clipboard | 0.7.3 | MIT | linux |
| smol_str | 0.2.2 | MIT OR Apache-2.0 | mac, linux, windows |
| socket-pktinfo | 0.4.2 | MIT | mac, linux, windows |
| socket2 | 0.6.5 | MIT OR Apache-2.0 | mac, linux, windows |
| spin | 0.9.9 | MIT | mac, linux, windows |
| spirv | 0.3.0+sdk-1.3.268.0 | Apache-2.0 | mac, linux, windows |
| stable_deref_trait | 1.2.1 | MIT OR Apache-2.0 | mac, linux, windows |
| static_assertions | 1.1.0 | MIT OR Apache-2.0 | mac, linux, windows |
| strict-num | 0.1.1 | MIT | linux |
| strum | 0.26.3 | MIT | mac, linux, windows |
| strum_macros | 0.26.4 | MIT | mac, linux, windows |
| syn | 2.0.119 | MIT OR Apache-2.0 | mac, linux, windows |
| syn | 3.0.10 | MIT OR Apache-2.0 | mac, linux, windows |
| synstructure | 0.14.0 | MIT | mac, linux, windows |
| task-local | 0.1.1 | MIT OR Apache-2.0 | linux |
| termcolor | 1.4.1 | Unlicense OR MIT | mac, linux, windows |
| thiserror | 1.0.69 | MIT OR Apache-2.0 | mac, linux, windows |
| thiserror | 2.0.21 | MIT OR Apache-2.0 | mac, linux, windows |
| thiserror-impl | 1.0.69 | MIT OR Apache-2.0 | mac, linux, windows |
| thiserror-impl | 2.0.21 | MIT OR Apache-2.0 | mac, linux, windows |
| tiff | 0.11.3 | MIT | mac, linux, windows |
| tiny-skia | 0.11.4 | BSD-3-Clause | linux |
| tiny-skia-path | 0.11.4 | BSD-3-Clause | linux |
| tinystr | 0.8.5 | Unicode-3.0 | mac, linux, windows |
| toml_datetime | 1.1.3+spec-1.1.0 | MIT OR Apache-2.0 | linux |
| toml_edit | 0.25.21+spec-1.1.0 | MIT OR Apache-2.0 | linux |
| toml_parser | 1.1.7+spec-1.1.0 | MIT OR Apache-2.0 | linux |
| tracing | 0.1.44 | MIT | mac, linux, windows |
| tracing-attributes | 0.1.31 | MIT | mac, linux, windows |
| tracing-core | 0.1.36 | MIT | mac, linux, windows |
| tray-icon | 0.27.0 | MIT OR Apache-2.0 | mac, linux, windows |
| ttf-parser | 0.25.1 | MIT OR Apache-2.0 | mac, linux, windows |
| type-map | 0.5.1 | MIT/Apache-2.0 | mac, linux, windows |
| typenum | 1.20.1 | MIT OR Apache-2.0 | linux |
| unicode-ident | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 | mac, linux, windows |
| unicode-segmentation | 1.13.3 | MIT OR Apache-2.0 | windows |
| unicode-width | 0.1.14 | MIT OR Apache-2.0 | mac, linux, windows |
| unicode-xid | 0.2.6 | MIT OR Apache-2.0 | mac, linux, windows |
| url | 2.5.9 | MIT OR Apache-2.0 | mac, linux, windows |
| utf8_iter | 1.1.0 | Apache-2.0 OR MIT | mac, linux, windows |
| utf_types | 1.0.0 | Apache-2.0 OR MIT | mac, linux, windows |
| uuid | 1.29.3 | Apache-2.0 OR MIT | linux |
| version_check | 0.9.5 | MIT/Apache-2.0 | mac, linux, windows |
| wayland-backend | 0.3.17 | MIT | linux |
| wayland-client | 0.31.15 | MIT | linux |
| wayland-csd-frame | 0.3.0 | MIT | linux |
| wayland-cursor | 0.31.14 | MIT | linux |
| wayland-protocols | 0.32.13 | MIT | linux |
| wayland-protocols-experimental | 20250721.0.1 | MIT | linux |
| wayland-protocols-misc | 0.3.12 | MIT | linux |
| wayland-protocols-plasma | 0.3.12 | MIT | linux |
| wayland-protocols-wlr | 0.3.12 | MIT | linux |
| wayland-scanner | 0.31.11 | MIT | linux |
| wayland-sys | 0.31.11 | MIT | linux |
| web-time | 1.1.0 | MIT OR Apache-2.0 | mac, linux, windows |
| webbrowser | 1.2.7 | MIT OR Apache-2.0 | mac, linux, windows |
| weezl | 0.1.12 | MIT OR Apache-2.0 | mac, linux, windows |
| wgpu | 24.0.5 | MIT OR Apache-2.0 | mac, linux, windows |
| wgpu-core | 24.0.5 | MIT OR Apache-2.0 | mac, linux, windows |
| wgpu-hal | 24.0.4 | MIT OR Apache-2.0 | mac, linux, windows |
| wgpu-types | 24.0.0 | MIT OR Apache-2.0 | mac, linux, windows |
| winapi | 0.3.9 | MIT/Apache-2.0 | windows |
| winapi-util | 0.1.11 | Unlicense OR MIT | windows |
| winapi-x86_64-pc-windows-gnu | 0.4.0 | MIT/Apache-2.0 | windows |
| windows | 0.58.0 | MIT OR Apache-2.0 | windows |
| windows-core | 0.58.0 | MIT OR Apache-2.0 | windows |
| windows-implement | 0.58.0 | MIT OR Apache-2.0 | windows |
| windows-interface | 0.58.0 | MIT OR Apache-2.0 | windows |
| windows-link | 0.2.1 | MIT OR Apache-2.0 | windows |
| windows-result | 0.2.0 | MIT OR Apache-2.0 | windows |
| windows-strings | 0.1.0 | MIT OR Apache-2.0 | windows |
| windows-sys | 0.52.0 | MIT OR Apache-2.0 | windows |
| windows-sys | 0.59.0 | MIT OR Apache-2.0 | windows |
| windows-sys | 0.61.2 | MIT OR Apache-2.0 | windows |
| windows-targets | 0.52.6 | MIT OR Apache-2.0 | windows |
| windows_x86_64_gnu | 0.52.6 | MIT OR Apache-2.0 | windows |
| winit | 0.30.13 | Apache-2.0 | mac, linux, windows |
| winnow | 1.0.5 | MIT | linux |
| writeable | 0.6.4 | Unicode-3.0 | mac, linux, windows |
| x11-dl | 2.21.0 | MIT | linux |
| x11rb | 0.13.2 | MIT OR Apache-2.0 | linux |
| x11rb-protocol | 0.13.2 | MIT OR Apache-2.0 | linux |
| xcursor | 0.3.11 | MIT | linux |
| xdg-home | 1.3.0 | MIT | linux |
| xkbcommon-dl | 0.4.2 | MIT | linux |
| xkeysym | 0.2.1 | MIT OR Apache-2.0 OR Zlib | linux |
| xml-rs | 0.8.29 | MIT | linux, windows |
| yoke | 0.8.4 | Unicode-3.0 | mac, linux, windows |
| yoke-derive | 0.8.4 | Unicode-3.0 | mac, linux, windows |
| zbus | 4.4.0 | MIT | linux |
| zbus | 5.19.0 | MIT | linux |
| zbus-lockstep | 0.4.4 | MIT | linux |
| zbus-lockstep-macros | 0.4.4 | MIT | linux |
| zbus_macros | 4.4.0 | MIT | linux |
| zbus_macros | 5.19.0 | MIT | linux |
| zbus_names | 3.0.0 | MIT | linux |
| zbus_names | 4.3.5 | MIT | linux |
| zbus_xml | 4.0.0 | MIT | linux |
| zcheapstr | 1.4.0 | MIT | linux |
| zerocopy | 0.8.66 | BSD-2-Clause OR Apache-2.0 OR MIT | mac, linux, windows |
| zerocopy-derive | 0.8.66 | BSD-2-Clause OR Apache-2.0 OR MIT | mac, linux, windows |
| zerofrom | 0.1.8 | Unicode-3.0 | mac, linux, windows |
| zerofrom-derive | 0.1.8 | Unicode-3.0 | mac, linux, windows |
| zerotrie | 0.2.5 | Unicode-3.0 | mac, linux, windows |
| zerovec | 0.11.9 | Unicode-3.0 | mac, linux, windows |
| zerovec-derive | 0.11.7 | Unicode-3.0 | mac, linux, windows |
| zlib-rs | 0.6.9 | Zlib | mac, linux, windows |
| zune-core | 0.5.3 | MIT OR Apache-2.0 OR Zlib | mac, linux, windows |
| zune-jpeg | 0.5.15 | MIT OR Apache-2.0 OR Zlib | mac, linux, windows |
| zvariant | 4.2.0 | MIT | linux |
| zvariant | 5.15.1 | MIT | linux |
| zvariant_derive | 4.2.0 | MIT | linux |
| zvariant_derive | 5.15.1 | MIT | linux |
| zvariant_utils | 2.1.0 | MIT | linux |
| zvariant_utils | 4.2.0 | MIT | linux |
