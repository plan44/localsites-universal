//! Linux popup fallback runs in its own process, keeping the tray event loop alive.
use crate::{app_icon, browser::Browser};
use eframe::egui::{self, Color32, RichText};
use localsites::discovery::{Discovery, Site};
use std::{io::{Read, Write}, process::{Child, Command, Stdio}, sync::{Arc, Mutex}, time::Duration};

pub struct PopupChild { child: Child, browser: Browser }
fn encode_sites(sites: &[Site]) -> String {
    sites.iter().map(|s| url::form_urlencoded::Serializer::new(String::new())
        .append_pair("id", &s.id).append_pair("name", &s.name).append_pair("hostname", &s.hostname)
        .append_pair("url", &s.url).append_pair("secure", if s.secure { "1" } else { "0" }).finish() + "\n").collect()
}
fn decode_sites(input: &str) -> Vec<Site> {
    input.lines().filter_map(|line| {
        let f: std::collections::HashMap<_, _> = url::form_urlencoded::parse(line.as_bytes()).into_owned().collect();
        Some(Site { id: f.get("id")?.clone(), name: f.get("name")?.clone(), hostname: f.get("hostname")?.clone(),
            url: f.get("url")?.clone(), secure: f.get("secure")? == "1" })
    }).collect()
}
pub fn spawn_popup(x: i32, y: i32, browser: Browser, sites: &[Site]) -> Result<PopupChild, String> {
    let mut child = Command::new(std::env::current_exe().map_err(|e| e.to_string())?)
        .args(["--tray-popup", &x.to_string(), &y.to_string(), browser.key()])
        .stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().map_err(|e| e.to_string())?;
    if let Err(error) = child.stdin.take().unwrap().write_all(encode_sites(sites).as_bytes()) {
        let _ = child.kill(); let _ = child.wait(); return Err(error.to_string());
    }
    Ok(PopupChild { child, browser })
}
pub fn wait_popup(popup: PopupChild) -> (Browser, bool, Option<String>) {
    match popup.child.wait_with_output() {
        Ok(output) if output.status.success() => {
            let text = String::from_utf8_lossy(&output.stdout);
            let mut browser = popup.browser;
            let mut quit = false;
            for line in text.lines() {
                if let Some(choice) = line.strip_prefix("browser:").and_then(Browser::from_key) { browser = choice; }
                if line == "quit" { quit = true; }
            }
            (browser, quit, None)
        }
        Ok(output) => (popup.browser, false, Some(format!("Could not show menu: {}", output.status))),
        Err(error) => (popup.browser, false, Some(error.to_string())),
    }
}
pub fn spawn_about() -> Result<(), String> {
    let mut child = Command::new(std::env::current_exe().map_err(|e| e.to_string())?)
        .arg("--about").stdin(Stdio::null()).stdout(Stdio::null()).spawn().map_err(|e| e.to_string())?;
    std::thread::spawn(move || { let _ = child.wait(); });
    Ok(())
}
pub fn run_command() -> Result<bool, Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let about = args.first().is_some_and(|arg| arg == "--about");
    let popup = args.first().is_some_and(|arg| arg == "--tray-popup");
    if !about && !popup { return Ok(false); }
    let mut browser = Browser::System;
    let mut viewport = egui::ViewportBuilder::default().with_app_id("localsites").with_icon(app_icon())
        .with_inner_size(if about { [340.0, 380.0] } else { [440.0, 430.0] }).with_resizable(false);
    let mut discovery = None;
    if popup {
        if args.len() != 4 { return Err("Invalid tray popup arguments".into()); }
        let x: f32 = args[1].parse()?;
        let y: f32 = args[2].parse()?;
        browser = Browser::from_key(&args[3]).ok_or("Invalid browser")?;
        // Coordinates are hints; Wayland compositors decide actual placement.
        viewport = viewport.with_position([x, if y > 430.0 { y - 430.0 } else { y }]).with_decorations(false).with_always_on_top().with_taskbar(false);
        let mut snapshot = String::new();
        std::io::stdin().read_to_string(&mut snapshot)?;
        let mut live = Discovery::new();
        for site in decode_sites(&snapshot) { live.sites.insert(site.id.clone(), site); }
        discovery = Some(live);
    }
    let result = Arc::new(Mutex::new((browser, false)));
    let ui_result = result.clone();
    eframe::run_native(if about { "About LocalSites" } else { "LocalSites" }, eframe::NativeOptions { viewport, ..Default::default() },
        Box::new(move |cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::light());
            Ok(Box::new(Panel { discovery, browser, error: None, focused: false, result: ui_result }))
        })).map_err(|e| e.to_string())?;
    if popup {
        let (browser, quit) = *result.lock().unwrap();
        println!("browser:{}", browser.key());
        if quit { println!("quit"); }
    }
    Ok(true)
}
struct Panel {
    discovery: Option<Discovery>, browser: Browser, error: Option<String>, focused: bool,
    result: Arc<Mutex<(Browser, bool)>>,
}
impl eframe::App for Panel {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        let about = self.discovery.is_none();
        let focused = ctx.input(|i| i.viewport().focused.unwrap_or(false));
        if !about && (self.focused && !focused || ctx.input(|i| i.key_pressed(egui::Key::Escape))) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        self.focused |= focused;
        egui::CentralPanel::default().frame(egui::Frame::new().fill(Color32::from_rgb(241, 241, 239)).inner_margin(10)).show(ctx, |ui| {
            if let Some(discovery) = &mut self.discovery {
                discovery.poll();
                if let Some(error) = discovery.error.take() { self.error = Some(error); }
                ui.label(RichText::new(self.browser.heading()).size(12.0).color(Color32::GRAY));
                let sites = discovery.sorted();
                if sites.is_empty() { ui.label("Looking for local websites…"); }
                let list_width = ui.available_width();
                egui::ScrollArea::vertical().auto_shrink([false, false]).max_height(285.0).show(ui, |ui| {
                    ui.set_min_width(list_width);
                    for site in sites {
                        let label = format!("{}{}", site.name, if site.secure { " 🔒" } else { "" });
                        if ui.add(egui::Button::new(label).frame(false).truncate()).on_hover_text(&site.url).clicked() {
                            match self.browser.open(&site.url) {
                                Ok(()) => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
                                Err(error) => self.error = Some(error),
                            }
                        }
                    }
                });
                ui.separator();
                egui::ComboBox::from_id_salt("browser").selected_text("Open in browser").show_ui(ui, |ui| {
                    for browser in Browser::LINUX_CHOICES {
                        ui.selectable_value(&mut self.browser, browser, browser.heading().trim_end_matches(':'));
                    }
                });
                self.result.lock().unwrap().0 = self.browser;
                if ui.button("About LocalSites…").clicked() {
                    if let Err(error) = spawn_about() { self.error = Some(error); }
                    else { ctx.send_viewport_cmd(egui::ViewportCommand::Close); }
                }
                let mut enabled = crate::autostart::enabled();
                if ui.checkbox(&mut enabled, "Launch at login").changed() {
                    if let Err(error) = crate::autostart::set_enabled(enabled) { self.error = Some(error); }
                }
                if ui.button("Quit LocalSites").clicked() {
                    self.result.lock().unwrap().1 = true;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            } else {
                ui.vertical_centered(|ui| {
                    let icon = app_icon();
                    let texture = ctx.load_texture("app-icon", egui::ColorImage::from_rgba_unmultiplied(
                        [icon.width as usize, icon.height as usize], &icon.rgba), Default::default());
                    ui.add_space(10.0);
                    ui.image((texture.id(), egui::vec2(64.0, 64.0)));
                    ui.heading("LocalSites");
                    ui.label(format!("v{}", env!("CARGO_PKG_VERSION")));
                    ui.add_space(12.0);
                    ui.label("Find local websites and open them in your browser.");
                    ui.add_space(8.0);
                    ui.label("Original icons © plan44.");
                    ui.add_space(12.0);
                    ui.label("Choose Firefox, Chrome, Chromium or Opera from ‘Open in browser’ in the menu.");
                    ui.label("Linux panel menus do not reliably provide modifier keys.");
                    ui.add_space(12.0);
                    if ui.button("Close").clicked() { ctx.send_viewport_cmd(egui::ViewportCommand::Close); }
                });
            }
            if let Some(error) = &self.error { ui.colored_label(Color32::DARK_RED, error); }
        });
        ctx.request_repaint_after(Duration::from_millis(250));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn snapshot_preserves_unicode_and_delimiters() {
        let sites = vec![Site { id: "a\nb".into(), name: "Ü & =\n🔒".into(), hostname: "demo.local".into(),
            url: "https://demo.local/a?b=1&c=2".into(), secure: true }];
        assert_eq!(decode_sites(&encode_sites(&sites)), sites);
    }
    #[test]
    fn browser_choices_round_trip() {
        for browser in Browser::LINUX_CHOICES { assert_eq!(Browser::from_key(browser.key()), Some(browser)); }
        assert_eq!(Browser::from_key("shell-command"), None);
    }
}
