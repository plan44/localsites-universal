//! AppKit's standard About panel, explicitly activated for a menu-bar-only app.
use objc2::{rc::Retained, runtime::AnyObject, AnyThread, MainThreadMarker};
use objc2_app_kit::{
    NSApplication, NSImage, NSAboutPanelOptionApplicationName,
    NSAboutPanelOptionApplicationVersion, NSAboutPanelOptionApplicationIcon,
    NSAboutPanelOptionCredits,
};
use objc2_foundation::{NSAttributedString, NSData, NSDictionary, NSString};

pub fn show() {
    let mtm = MainThreadMarker::new().expect("About must open on the main thread");
    let app = NSApplication::sharedApplication(mtm);
    // Accessory apps do not activate when their status menu is opened. Merely
    // ordering the panel front can leave it behind the currently active app.
    #[allow(deprecated)]
    app.activateIgnoringOtherApps(true);

    let name = NSString::from_str("LocalSites");
    let version = NSString::from_str(env!("CARGO_PKG_VERSION"));
    let credits = NSAttributedString::from_nsstring(&NSString::from_str(
        "Bonjour websites menu as a substitute for Bonjour Bookmarks removed from Safari 11.\n\n\
         Original icons © plan44.\n\n\
         Opening menu with (or holding while it is open):\n\
         Opt (⌥) → Firefox\nCtrl (⌃) → Chrome\n\
         Opt-Shift (⌥⇧) → iCab\nCtrl-Shift (⌃⇧) → Opera\n\
         Ctrl-Opt (⌃⌥) → Safari\n\n\
         Cmd (⌘) is reserved for moving menu bar items."
    ));
    let icon = NSImage::initWithData(NSImage::alloc(), &NSData::with_bytes(include_bytes!("../assets/app-icon.png")))
        .expect("bundled original icon");
    // macOS displays Credits; the cross-platform metadata's Comments field is
    // ignored by AppKit, which previously hid all of the modifier hints.
    unsafe {
        let keys = [NSAboutPanelOptionApplicationName, NSAboutPanelOptionApplicationVersion,
            NSAboutPanelOptionApplicationIcon, NSAboutPanelOptionCredits];
        let values: Vec<Retained<AnyObject>> = vec![
            Retained::into_super(Retained::into_super(name)),
            Retained::into_super(Retained::into_super(version)),
            Retained::into_super(Retained::into_super(icon)),
            Retained::into_super(Retained::into_super(credits)),
        ];
        app.orderFrontStandardAboutPanelWithOptions(&NSDictionary::from_retained_objects(&keys, &values));
    }
}
