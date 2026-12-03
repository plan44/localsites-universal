#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
mod browser;
mod autostart;
#[cfg(any(target_os = "linux", test))]
mod linux_ui;
#[cfg(target_os = "macos")]
mod about;
use browser::Browser;
use eframe::egui::{self, Color32, RichText};
use localsites::discovery::{Discovery, Site};
use std::{collections::HashMap, path::PathBuf, time::{Duration, Instant}, sync::Arc};
use tray_icon::{menu::{Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem}, TrayIcon, TrayIconBuilder};
#[cfg(target_os = "windows")]
use tray_icon::menu::AboutMetadata;
use winit::{application::ApplicationHandler, event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy}};

fn app_icon() -> egui::IconData {
    let image = image::load_from_memory(include_bytes!("../assets/app-icon.png")).expect("bundled original icon").into_rgba8();
    egui::IconData { width: image.width(), height: image.height(), rgba: image.into_raw() }
}

const NOTICE_DURATION: Duration = Duration::from_secs(8);

#[derive(Default)]
struct Notice(Option<(String, Instant)>);
impl Notice {
    fn show(&mut self, message: String, now: Instant) {
        eprintln!("{message}");
        // Native menus do not wrap: keep diagnostics from widening the popup.
        let compact = message.split_whitespace().collect::<Vec<_>>().join(" ");
        let text = if compact.chars().count() > 48 {
            format!("{}…", compact.chars().take(47).collect::<String>())
        } else { compact };
        self.0 = Some((text, now + NOTICE_DURATION));
    }
    fn expire(&mut self, now: Instant) -> bool {
        if self.0.as_ref().is_some_and(|(_, deadline)| now >= *deadline) {
            self.0 = None;
            true
        } else { false }
    }
    fn text(&self) -> Option<&str> { self.0.as_ref().map(|(text, _)| text.as_str()) }
}

struct Tray {
    _icon: TrayIcon,
    menu: Menu,
    links: HashMap<MenuId, String>,
    heading: MenuItem,
    #[cfg(any(target_os = "linux", test))]
    browser: Browser,
    #[cfg(target_os = "macos")]
    _modifiers: browser::mac::ModifierWatch,
}

impl Tray {
    fn new() -> Result<Self, String> {
        // The original monochrome status asset is a macOS template. Other panels
        // use the original colour app icon so it stays visible on light/dark themes.
        let bytes: &[u8] = if cfg!(target_os = "macos") { include_bytes!("../assets/status-icon.png") } else { include_bytes!("../assets/app-icon.png") };
        let image = image::load_from_memory(bytes).map_err(|e| e.to_string())?.into_rgba8();
        // Size the visible artwork, rather than the transparent PNG canvas, to
        // 18 points. Preserve the original pixels for sharp Retina rendering.
        let scale = if cfg!(target_os = "macos") {
            let bounds = image.enumerate_pixels().filter(|(_, _, pixel)| pixel[3] != 0)
                .fold(None::<(u32, u32, u32, u32)>, |bounds, (x, y, _)| match bounds {
                    None => Some((x, y, x, y)),
                    Some((left, top, right, bottom)) => Some((left.min(x), top.min(y), right.max(x), bottom.max(y))),
                });
            bounds.map(|(left, top, right, bottom)| (right - left + 1).max(bottom - top + 1) as f64 / 18.0).unwrap_or(1.0)
        } else { 1.0 };
        let icon = tray_icon::Icon::from_rgba_with_scale(image.as_raw().clone(), image.width(), image.height(), scale).map_err(|e| e.to_string())?;
        let menu = Menu::new();
        #[cfg(target_os = "macos")]
        let builder = TrayIconBuilder::new().with_icon_templated(icon);
        #[cfg(not(target_os = "macos"))]
        let builder = TrayIconBuilder::new().with_icon(icon);
        let icon = builder
            .with_tooltip("LocalSites · websites on your network").with_menu(Box::new(menu.clone()))
            .with_menu_on_left_click(true).build().map_err(|e| e.to_string())?;
        let heading = MenuItem::new(Browser::current().heading(), false, None);
        #[cfg(target_os = "macos")]
        let modifiers = browser::mac::ModifierWatch::new(heading.clone());
        let mut tray = Self { _icon: icon, menu, links: HashMap::new(), heading,
            #[cfg(any(target_os = "linux", test))]
            browser: Browser::System,
            #[cfg(target_os = "macos")]
            _modifiers: modifiers,
        };
        tray.update(&[], None)?;
        Ok(tray)
    }

    fn update(&mut self, sites: &[Site], notice: Option<&str>) -> Result<(), String> {
        // Keep the same menu attached to the icon while replacing its contents.
        while self.menu.remove_at(0).is_some() {}
        self.links.clear();
        #[cfg(any(target_os = "linux", test))]
        self.heading.set_text(self.browser.heading());
        self.menu.append(&self.heading).map_err(|e| e.to_string())?;
        if sites.is_empty() {
            self.menu.append(&MenuItem::new("Looking for local websites…", false, None)).map_err(|e| e.to_string())?;
        }
        for site in sites {
            let item = MenuItem::new(format!("{}{}", site.name, if site.secure { " 🔒" } else { "" }), true, None);
            self.links.insert(item.id().clone(), site.url.clone());
            self.menu.append(&item).map_err(|e| e.to_string())?;
        }
        if let Some(notice) = notice {
            self.menu.append(&MenuItem::new(notice, false, None)).map_err(|e| e.to_string())?;
        }
        self.menu.append(&PredefinedMenuItem::separator()).map_err(|e| e.to_string())?;
        #[cfg(any(target_os = "linux", test))]
        {
            let browsers = tray_icon::menu::Submenu::new("Open in browser", true);
            for browser in Browser::LINUX_CHOICES {
                browsers.append(&tray_icon::menu::CheckMenuItem::with_id(
                    format!("browser:{}", browser.key()), browser.heading().trim_end_matches(':'),
                    true, browser == self.browser, None)).map_err(|e| e.to_string())?;
            }
            self.menu.append(&browsers).map_err(|e| e.to_string())?;
        }
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        self.menu.append(&MenuItem::with_id("about", "About LocalSites…", true, None)).map_err(|e| e.to_string())?;
        #[cfg(target_os = "windows")]
        {
        let icon = app_icon();
        let icon = tray_icon::menu::Icon::from_rgba(icon.rgba, icon.width, icon.height).map_err(|e| e.to_string())?;
        self.menu.append(&PredefinedMenuItem::about(Some("About LocalSites…"), Some(AboutMetadata {
            name: Some("LocalSites".into()), version: Some("0.1".into()), icon: Some(icon),
            comments: Some("Find local websites and open them in your default browser.\n\nRequires Windows 10 or later (64-bit).\n\nClick the LocalSites system tray icon to see websites on your network. Select a website to open it, or choose Quit LocalSites to exit.\n\nOriginal icons © plan44.".into()),
            ..Default::default()
        }))).map_err(|e| e.to_string())?;
        }
        self.menu.append(&tray_icon::menu::CheckMenuItem::with_id("autostart", "Launch at login", true, autostart::enabled(), None)).map_err(|e| e.to_string())?;
        self.menu.append(&MenuItem::with_id("quit", "Quit LocalSites", true, None)).map_err(|e| e.to_string())?;
        Ok(())
    }
}

#[derive(Debug)]
enum Event {
    Tick, Menu(MenuEvent, Browser),
    #[cfg(any(target_os = "linux", test))]
    PrimaryClick(i32, i32),
    #[cfg(any(target_os = "linux", test))]
    PopupClosed(Browser, bool, Option<String>),
}

struct TrayApp {
    discovery: Discovery,
    tray: Option<Tray>,
    proxy: EventLoopProxy<Event>,
    failed: bool,
    notice: Notice,
    #[cfg(any(target_os = "linux", test))]
    popup_open: bool,
}

impl ApplicationHandler<Event> for TrayApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.tray.is_some() { return; }
        match Tray::new() {
            Ok(tray) => self.tray = Some(tray),
            Err(error) => {
                eprintln!("Could not create the LocalSites tray icon: {error}");
                self.failed = true;
                event_loop.exit();
                return;
            }
        }
        #[cfg(any(target_os = "linux", test))]
        {
            let proxy = self.proxy.clone();
            tray_icon::TrayIconEvent::set_event_handler(Some(move |event| {
                if let tray_icon::TrayIconEvent::Click { position, button: tray_icon::MouseButton::Left,
                    button_state: tray_icon::MouseButtonState::Up, .. } = event {
                    let _ = proxy.send_event(Event::PrimaryClick(position.x as i32, position.y as i32));
                }
            }));
        }
        let proxy = self.proxy.clone();
        MenuEvent::set_event_handler(Some(Arc::new(move |event| { let _ = proxy.send_event(Event::Menu(event, Browser::current())); })));
        let proxy = self.proxy.clone();
        std::thread::spawn(move || loop {
            std::thread::sleep(Duration::from_millis(250));
            if proxy.send_event(Event::Tick).is_err() { break; }
        });
    }

    fn window_event(&mut self, _: &ActiveEventLoop, _: winit::window::WindowId, _: winit::event::WindowEvent) {}

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: Event) {
        let mut changed = self.discovery.poll();
        let now = Instant::now();
        changed |= self.notice.expire(now);
        if let Some(error) = self.discovery.error.take() {
            self.notice.show(error, now);
            changed = true;
        }
        #[cfg(any(target_os = "linux", test))]
        match &event {
            Event::PrimaryClick(x, y) if !self.popup_open => {
                match linux_ui::spawn_popup(*x, *y, self.tray.as_ref().unwrap().browser, &self.discovery.sorted()) {
                    Ok(child) => {
                        self.popup_open = true;
                        let proxy = self.proxy.clone();
                        std::thread::spawn(move || {
                            let (browser, quit, error) = linux_ui::wait_popup(child);
                            let _ = proxy.send_event(Event::PopupClosed(browser, quit, error));
                        });
                    }
                    Err(error) => { self.notice.show(error, now); changed = true; }
                }
            }
            Event::PopupClosed(browser, quit, error) => {
                self.popup_open = false;
                if *quit { event_loop.exit(); return; }
                self.tray.as_mut().unwrap().browser = *browser;
                if let Some(error) = error { self.notice.show(error.clone(), now); }
                changed = true;
            }
            _ => {}
        }
        if let Event::Menu(event, browser) = event {
            #[cfg(any(target_os = "linux", test))]
            let browser = {
                let _ = browser;
                let tray = self.tray.as_mut().unwrap();
                if let Some(choice) = event.id.as_ref().strip_prefix("browser:").and_then(Browser::from_key) {
                    tray.browser = choice;
                    changed = true;
                }
                tray.browser
            };
            if event.id == MenuId::new("autostart") {
                if let Err(error) = autostart::set_enabled(!autostart::enabled()) {
                    self.notice.show(format!("Could not change launch at login: {error}"), now);
                }
                changed = true;
            }
            if event.id == MenuId::new("quit") { event_loop.exit(); return; }
            #[cfg(target_os = "macos")]
            if event.id == MenuId::new("about") { about::show(); }
            #[cfg(any(target_os = "linux", test))]
            if event.id == MenuId::new("about") {
                if let Err(error) = linux_ui::spawn_about() { self.notice.show(error, now); changed = true; }
            }
            if let Some(url) = self.tray.as_ref().and_then(|tray| tray.links.get(&event.id)) {
                if let Err(error) = browser.open(url) {
                    self.notice.show(format!("Could not open browser: {error}"), now);
                    changed = true;
                }
            }
        }
        if changed {
            if let Some(tray) = &mut self.tray {
                if let Err(error) = tray.update(&self.discovery.sorted(), self.notice.text()) { eprintln!("Could not update tray menu: {error}"); }
            }
        }
    }
}

// The screenshot renderer is a developer-only preview of the tray's list.
// Normal launches use the native tray event loop; Linux opens UI on activation.
struct MenuPreview {
    discovery: Discovery,
    path: PathBuf,
    frames: usize,
    requested: bool,
}
impl eframe::App for MenuPreview {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.discovery.poll();
        self.frames += 1;
        let sites = self.discovery.sorted();
        egui::CentralPanel::default().frame(egui::Frame::new().fill(Color32::from_rgb(241, 241, 239)).inner_margin(10)).show(ctx, |ui| {
            ui.label(RichText::new(Browser::current().heading()).size(12.0).color(Color32::GRAY));
            if sites.is_empty() { ui.label("Looking for local websites…"); }
            let list_width = ui.available_width();
            // Keep About and Quit visible even on networks with many services.
            egui::ScrollArea::vertical().auto_shrink([false, false]).max_height((ui.available_height() - 80.0).max(30.0)).show(ui, |ui| {
                ui.set_min_width(list_width);
                for site in sites {
                    ui.add(egui::Label::new(RichText::new(format!("{}{}", site.name, if site.secure { " 🔒" } else { "" })).size(14.0)).truncate());
                }
            });
            ui.separator();
            ui.label("About LocalSites…");
            let mut enabled = autostart::enabled();
            ui.checkbox(&mut enabled, "Launch at login");
            ui.label("Quit LocalSites");
        });
        if let Some(capture) = ctx.input(|input| input.events.iter().find_map(|event| {
            if let egui::Event::Screenshot { image, .. } = event { Some(image.clone()) } else { None }
        })) {
            let pixels: Vec<u8> = capture.pixels.iter().flat_map(|pixel| pixel.to_array()).collect();
            if let Err(error) = image::save_buffer(&self.path, &pixels, capture.size[0] as u32, capture.size[1] as u32, image::ColorType::Rgba8) {
                eprintln!("Could not save screenshot: {error}"); std::process::exit(1);
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        } else if self.frames >= 120 && !self.requested {
            self.requested = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
        } else if self.frames > 720 { eprintln!("Screenshot timed out"); std::process::exit(1); }
        ctx.request_repaint_after(Duration::from_millis(16));
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(any(target_os = "linux", test))]
    if linux_ui::run_command()? { return Ok(()); }
    let mut args = std::env::args_os().skip(1);
    let mut screenshot = None;
    while let Some(arg) = args.next() {
        if arg == "--screenshot" {
            screenshot = Some(PathBuf::from(args.next().ok_or("--screenshot requires a PNG filename")?));
        } else if arg == "--help" {
            println!("LocalSites: a menu bar/system tray website finder.\nUsage: localsites [--screenshot <file.png>]"); return Ok(());
        } else { return Err(format!("Unknown argument: {}", arg.to_string_lossy()).into()); }
    }
    if let Some(path) = screenshot {
        if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) { std::fs::create_dir_all(parent)?; }
        let options = eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([380.0, 340.0]).with_decorations(false).with_active(false).with_icon(app_icon()),
            ..Default::default()
        };
        eframe::run_native("LocalSites menu preview", options, Box::new(move |cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::light());
            Ok(Box::new(MenuPreview { discovery: Discovery::new(), path, frames: 0, requested: false }))
        })).map_err(|e| e.to_string())?;
        return Ok(());
    }
    let mut builder = EventLoop::<Event>::with_user_event();
    #[cfg(target_os = "macos")]
    {
        use winit::platform::macos::{ActivationPolicy, EventLoopBuilderExtMacOS};
        builder.with_activation_policy(ActivationPolicy::Accessory).with_activate_ignoring_other_apps(false);
    }
    let event_loop = builder.build()?;
    event_loop.set_control_flow(ControlFlow::Wait);
    let mut app = TrayApp { discovery: Discovery::new(), tray: None, proxy: event_loop.create_proxy(), failed: false, notice: Notice::default(),
        #[cfg(any(target_os = "linux", test))]
        popup_open: false,
    };
    event_loop.run_app(&mut app)?;
    if app.failed { return Err("LocalSites needs a desktop with a system tray host".into()); }
    Ok(())
}

#[cfg(test)]
mod notice_tests {
    use super::*;

    #[test]
    fn long_unicode_errors_are_compact_single_rows() {
        let mut notice = Notice::default();
        notice.show(format!("Could not open browser:\n{}", "é界".repeat(100)), Instant::now());
        let text = notice.text().unwrap();
        assert_eq!(text.chars().count(), 48);
        assert!(text.ends_with('…'));
        assert!(!text.contains('\n'));
    }

    #[test]
    fn errors_expire_and_new_errors_restart_the_timer() {
        let now = Instant::now();
        let mut notice = Notice::default();
        notice.show("First error".into(), now);
        assert!(!notice.expire(now + Duration::from_secs(7)));
        notice.show("Second error".into(), now + Duration::from_secs(7));
        assert!(!notice.expire(now + NOTICE_DURATION));
        assert_eq!(notice.text(), Some("Second error"));
        assert!(notice.expire(now + Duration::from_secs(15)));
        assert_eq!(notice.text(), None);
        assert!(!notice.expire(now + Duration::from_secs(16)));
    }
}
