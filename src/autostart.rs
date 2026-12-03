//! Per-user login startup. Nothing is registered until the user opts in.
#[cfg(not(target_os = "windows"))]
use std::{fs, path::PathBuf};

#[cfg(not(target_os = "windows"))]
fn entry_path() -> Result<PathBuf, String> {
    let home = std::env::var_os("HOME").ok_or("Cannot find your home folder")?;
    #[cfg(target_os = "macos")]
    return Ok(PathBuf::from(home).join("Library/LaunchAgents/ch.plan44.localsites.plist"));
    #[cfg(not(target_os = "macos"))]
    {
        let config = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from)
            .filter(|p| p.is_absolute()).unwrap_or_else(|| PathBuf::from(home).join(".config"));
        Ok(config.join("autostart/localsites.desktop"))
    }
}

#[cfg(target_os = "windows")]
fn registry(args: &[&str]) -> Result<std::process::Output, String> {
    use std::os::windows::process::CommandExt;
    std::process::Command::new("reg.exe").args(args).creation_flags(0x08000000)
        .output().map_err(|e| e.to_string())
}
#[cfg(target_os = "windows")]
const RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";

pub fn enabled() -> bool {
    #[cfg(target_os = "windows")]
    { registry(&["query", RUN_KEY, "/v", "LocalSites"]).is_ok_and(|o| o.status.success()) }
    #[cfg(not(target_os = "windows"))]
    { entry_path().is_ok_and(|p| p.is_file()) }
}

#[cfg(target_os = "macos")]
fn entry(exe: &str) -> String {
    let escaped = exe.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&apos;");
    format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\"><dict><key>Label</key><string>ch.plan44.localsites</string><key>ProgramArguments</key><array><string>{escaped}</string></array><key>RunAtLoad</key><true/></dict></plist>\n")
}
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn entry(exe: &str) -> String {
    // Desktop Exec quoting has its own escaping rules (including literal %).
    let escaped = exe.replace('\\', "\\\\").replace('"', "\\\"").replace('`', "\\`").replace('$', "\\$").replace('%', "%%");
    let command = format!("\"{escaped}\"").replace('\\', "\\\\");
    format!("[Desktop Entry]\nType=Application\nName=LocalSites\nExec={command}\nIcon=localsites\nTerminal=false\nX-GNOME-Autostart-enabled=true\n")
}

pub fn set_enabled(enable: bool) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        let output = if enable {
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            registry(&["add", RUN_KEY, "/v", "LocalSites", "/t", "REG_SZ", "/d", &format!("\"{}\"", exe.display()), "/f"])?
        } else {
            if !enabled() { return Ok(()); }
            registry(&["delete", RUN_KEY, "/v", "LocalSites", "/f"])?
        };
        if !output.status.success() { return Err(String::from_utf8_lossy(&output.stderr).trim().to_owned()); }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let path = entry_path()?;
        if enable {
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            let exe = exe.to_str().ok_or("App path must be valid Unicode")?;
            if exe.contains(['\n', '\r']) { return Err("App path contains a line break".into()); }
            fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
            fs::write(path, entry(exe)).map_err(|e| e.to_string())?;
        } else {
            match fs::remove_file(path) {
                Ok(()) => {},
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {},
                Err(e) => return Err(e.to_string()),
            }
        }
    }
    Ok(())
}

#[cfg(all(test, not(target_os = "windows")))]
mod tests {
    #[test]
    fn startup_path_is_encoded_as_one_argument() {
        let text = super::entry("/Applications/Local Sites & friends.app/bin/app");
        #[cfg(target_os = "macos")]
        assert!(text.contains("<string>/Applications/Local Sites &amp; friends.app/bin/app</string>"));
        #[cfg(target_os = "linux")]
        assert!(text.contains("Exec=\"/Applications/Local Sites & friends.app/bin/app\"\n"));
        assert!(!text.contains("KeepAlive"));
    }
}
