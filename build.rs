use std::{env, path::PathBuf, process::Command};
fn main() {
    println!("cargo:rerun-if-changed=assets/app-icon.ico");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") || env::var_os("CARGO_FEATURE_DESKTOP").is_none() { return; }
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let icon = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("assets/app-icon.ico");
    let rc = out.join("app.rc");
    std::fs::write(&rc, format!("1 ICON \"{}\"\n", icon.display().to_string().replace('\\', "/"))).unwrap();
    let msvc = env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc");
    let resource = out.join(if msvc { "app.res" } else { "app.o" });
    let mut command = if msvc { Command::new("rc.exe") } else { Command::new("x86_64-w64-mingw32-windres") };
    if msvc { command.arg("/nologo").arg(format!("/fo{}", resource.display())).arg(&rc); }
    else { command.arg(&rc).arg(&resource); }
    assert!(command.status().expect("Windows resource compiler required").success(), "Could not compile app icon");
    println!("cargo:rustc-link-arg-bin=localsites={}", resource.display());
}
