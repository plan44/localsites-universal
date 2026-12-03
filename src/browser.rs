#[cfg_attr(target_os = "windows", allow(dead_code))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Browser { #[default] System, Firefox, Chrome, #[cfg_attr(not(any(target_os = "linux", test)), allow(dead_code))] Chromium, ICab, Opera, Safari }
impl Browser {
    #[cfg(any(target_os = "macos", test))]
    pub fn from_modifiers(option: bool, control: bool, shift: bool, command: bool) -> Self {
        // Command belongs to macOS menu-bar rearrangement.
        if command { return Self::System; }
        match (option, control, shift) {
            (true, false, false) => Self::Firefox,
            (false, true, false) => Self::Chrome,
            (true, false, true) => Self::ICab,
            (false, true, true) => Self::Opera,
            (true, true, false) => Self::Safari,
            _ => Self::System,
        }
    }
    pub fn heading(self) -> String {
        format!("Open in {}:", match self {
            Self::System => "default browser", Self::Firefox => "Firefox", Self::Chrome => "Chrome",
            Self::Chromium => "Chromium", Self::ICab => "iCab", Self::Opera => "Opera", Self::Safari => "Safari",
        })
    }
    #[cfg(any(target_os = "linux", test))]
    pub const LINUX_CHOICES: [Self; 5] = [Self::System, Self::Firefox, Self::Chrome, Self::Chromium, Self::Opera];
    #[cfg(any(target_os = "linux", test))]
    pub fn key(self) -> &'static str {
        match self { Self::System => "system", Self::Firefox => "firefox", Self::Chrome => "chrome",
            Self::Chromium => "chromium", Self::Opera => "opera", Self::ICab => "icab", Self::Safari => "safari" }
    }
    #[cfg(any(target_os = "linux", test))]
    pub fn from_key(key: &str) -> Option<Self> {
        Self::LINUX_CHOICES.into_iter().find(|browser| browser.key() == key)
    }
    // Separate executable and URL arguments; advertised URLs never enter a shell.
    #[cfg(any(target_os = "linux", test))]
    fn open_linux(self, url: &str) -> Result<(), String> {
        let candidates: &[&str] = match self {
            Self::Firefox => &["firefox"], Self::Chrome => &["google-chrome", "google-chrome-stable"],
            Self::Chromium => &["chromium", "chromium-browser"], Self::Opera => &["opera"],
            _ => return Err("This browser is unavailable on Linux".into()),
        };
        for program in candidates {
            match std::process::Command::new(program).arg(url)
                .stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).spawn() {
                Ok(mut child) => {
                    // Reap the launcher without blocking the tray event loop.
                    std::thread::spawn(move || { let _ = child.wait(); });
                    return Ok(());
                }
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
                Err(error) => return Err(format!("{program}: {error}")),
            }
        }
        Err(format!("{} is not installed", self.key()))
    }
    pub fn current() -> Self {
        #[cfg(target_os = "macos")]
        {
            use objc2_app_kit::{NSEvent, NSEventModifierFlags as F};
            let f = NSEvent::modifierFlags_class();
            Self::from_modifiers(f.contains(F::Option), f.contains(F::Control), f.contains(F::Shift), f.contains(F::Command))
        }
        #[cfg(not(target_os = "macos"))]
        { Self::System }
    }
    pub fn open(self, url: &str) -> Result<(), String> {
        #[cfg(target_os = "macos")]
        if self != Self::System {
            let bundle = match self {
                Self::Firefox => "org.mozilla.firefox", Self::Chrome => "com.google.Chrome", Self::ICab => "de.icab.iCab",
                Self::Chromium => "org.chromium.Chromium", Self::Opera => "com.operasoftware.Opera", Self::Safari => "com.apple.Safari", Self::System => unreachable!(),
            };
            let output = std::process::Command::new("/usr/bin/open").args(["-b", bundle, url]).output().map_err(|e| e.to_string())?;
            return if output.status.success() { Ok(()) } else { Err(String::from_utf8_lossy(&output.stderr).trim().to_owned()) };
        }
        #[cfg(any(target_os = "linux", test))]
        if self != Self::System { return self.open_linux(url); }
        webbrowser::open(url).map_err(|e| e.to_string())
    }
}
#[cfg(target_os = "macos")]
pub mod mac {
    use super::Browser;
    use std::cell::RefCell;
    use objc2::rc::Retained;
    use objc2_foundation::{NSRunLoop, NSTimer, NSDefaultRunLoopMode};
    use objc2_app_kit::NSEventTrackingRunLoopMode;
    use tray_icon::menu::MenuItem;
    // Menu handles remain on the main thread; the sendable block captures nothing.
    thread_local! { static HEADER: RefCell<Option<(MenuItem, Browser)>> = const { RefCell::new(None) }; }
    pub struct ModifierWatch(Retained<NSTimer>);
    impl ModifierWatch {
        pub fn new(header: MenuItem) -> Self {
            let browser = Browser::current();
            header.set_text(browser.heading());
            HEADER.with(|s| *s.borrow_mut() = Some((header, browser)));
            let block = block2::RcBlock::new(|_: std::ptr::NonNull<NSTimer>| {
                HEADER.with(|s| {
                    if let Some((header, previous)) = s.borrow_mut().as_mut() {
                        let browser = Browser::current();
                        if browser != *previous { header.set_text(browser.heading()); *previous = browser; }
                    }
                });
            });
            // The tracking mode continues to fire while AppKit has the menu open.
            unsafe {
                let timer = NSTimer::timerWithTimeInterval_repeats_block(0.03, true, &block);
                let run_loop = NSRunLoop::mainRunLoop();
                run_loop.addTimer_forMode(&timer, NSDefaultRunLoopMode);
                run_loop.addTimer_forMode(&timer, NSEventTrackingRunLoopMode);
                Self(timer)
            }
        }
    }
    impl Drop for ModifierWatch {
        fn drop(&mut self) { self.0.invalidate(); HEADER.with(|s| *s.borrow_mut() = None); }
    }
}
#[cfg(test)]
mod tests {
    use super::{Browser, Browser::*};
    #[test]
    fn original_shortcuts_and_reserved_command() {
        for (bits, browser) in [System, Firefox, Chrome, Safari, System, ICab, Opera, System].into_iter().enumerate() {
            let (o, c, s) = (bits & 1 != 0, bits & 2 != 0, bits & 4 != 0);
            assert_eq!(Browser::from_modifiers(o, c, s, false), browser);
            assert_eq!(Browser::from_modifiers(o, c, s, true), System);
        }
    }
}
