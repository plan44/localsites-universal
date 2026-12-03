// Run only in an isolated process with a disposable config/home directory.
#[path = "../src/autostart.rs"]
mod autostart;
#[cfg(not(target_os = "windows"))]
fn main() {
    let root = std::env::args_os().nth(1).expect("disposable directory");
    std::env::set_var("HOME", &root);
    std::env::set_var("XDG_CONFIG_HOME", &root);
    assert!(!autostart::enabled());
    autostart::set_enabled(true).unwrap();
    assert!(autostart::enabled());
    autostart::set_enabled(true).unwrap();
    assert!(autostart::enabled());
    autostart::set_enabled(false).unwrap();
    assert!(!autostart::enabled());
    autostart::set_enabled(false).unwrap();
    println!("Autostart enable, persistence and disable passed");
}

#[cfg(target_os = "windows")]
fn main() { panic!("This disposable HOME check is only for macOS/Linux"); }
