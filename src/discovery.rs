//! Browse-only DNS-SD. No service registration or advertising entry point.
//! Kept independent of the UI so another platform can share this code.
use mdns_sd::{DaemonEvent, ResolvedService, ServiceDaemon, ServiceEvent};
use std::{collections::BTreeMap, sync::mpsc::{self, Receiver, Sender}, thread};

pub const TYPES: [&str; 2] = ["_http._tcp.local.", "_https._tcp.local."];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Site {
    pub id: String,
    pub name: String,
    pub hostname: String,
    pub url: String,
    pub secure: bool,
}

/// Construct an absolute URL while keeping TXT data confined to a path.
/// An advertised path cannot change the authority or scheme.
pub fn site_url(secure: bool, host: &str, port: u16, path: &str) -> Result<String, String> {
    if port == 0 { return Err("The service has no usable port".into()); }
    let scheme = if secure { "https" } else { "http" };
    let mut url = url::Url::parse(&format!("{scheme}://{host}/")).map_err(|e| e.to_string())?;
    url.set_port(Some(port)).map_err(|_| "Invalid service port")?;
    // TXT 'path' is a URI path, optionally with a query. Preserve existing % escapes.
    let path = if path.is_empty() { "/".to_owned() } else if path.starts_with('/') { path.to_owned() } else { format!("/{path}") };
    let path = path.replace('\\', "%5C");
    let base = url.as_str().trim_end_matches('/');
    let result = url::Url::parse(&format!("{base}{path}")).map_err(|e| e.to_string())?;
    if result.host_str() != url.host_str() || result.scheme() != scheme || result.port_or_known_default() != url.port_or_known_default() {
        return Err("Invalid advertised website path".into());
    }
    Ok(result.into())
}

fn site_from_service(info: &ResolvedService) -> Result<Site, String> {
    let secure = info.ty_domain.eq_ignore_ascii_case(TYPES[1]);
    let hostname = info.get_hostname().trim_end_matches('.').to_owned();
    // Prefer a resolved IPv4 address for HTTP: this works without a system .local
    // resolver on Linux/Windows. HTTPS keeps the name for certificate validation.
    let host = if secure { hostname.clone() } else {
        info.get_addresses_v4().iter().min().map(ToString::to_string).unwrap_or_else(|| hostname.clone())
    };
    let id = info.get_fullname().to_owned();
    let raw_name = id.strip_suffix(&format!(".{}", info.ty_domain)).unwrap_or(&id);
    let name = raw_name.replace("\\.", ".").replace("\\\\", "\\");
    Ok(Site { url: site_url(secure, &host, info.get_port(), info.get_property_val_str("path").unwrap_or("/"))?, id, name, hostname, secure })
}

enum Update { Upsert(Site), Remove(String), Error(String) }

pub struct Discovery {
    daemon: Option<ServiceDaemon>,
    receiver: Receiver<Update>,
    pub sites: BTreeMap<String, Site>,
    pub error: Option<String>,
}

impl Discovery {
    pub fn new() -> Self {
        let (sender, receiver) = mpsc::channel();
        let mut discovery = Self { daemon: None, receiver, sites: BTreeMap::new(), error: None };
        match Self::start(sender) {
            Ok(daemon) => discovery.daemon = Some(daemon),
            Err(error) => discovery.error = Some(error),
        }
        discovery
    }

    fn start(sender: Sender<Update>) -> Result<ServiceDaemon, String> {
        let daemon = ServiceDaemon::new().map_err(|e| e.to_string())?;
        for service_type in TYPES {
            let receiver = match daemon.browse(service_type) {
                Ok(receiver) => receiver,
                Err(error) => { let _ = daemon.shutdown(); return Err(error.to_string()); }
            };
            let sender = sender.clone();
            thread::spawn(move || {
                while let Ok(event) = receiver.recv() {
                    let update = match event {
                        ServiceEvent::ServiceResolved(info) => match site_from_service(&info) {
                            Ok(site) => Some(Update::Upsert(site)),
                            Err(error) => Some(Update::Error(error)),
                        },
                        ServiceEvent::ServiceRemoved(_, name) => Some(Update::Remove(name)),
                        _ => None,
                    };
                    if let Some(update) = update { if sender.send(update).is_err() { break; } }
                }
            });
        }
        if let Ok(receiver) = daemon.monitor() {
            thread::spawn(move || while let Ok(event) = receiver.recv() {
                if let DaemonEvent::Error(error) = event {
                    if sender.send(Update::Error(error.to_string())).is_err() { break; }
                }
            });
        }
        Ok(daemon)
    }

    pub fn poll(&mut self) -> bool {
        let mut changed = false;
        while let Ok(update) = self.receiver.try_recv() {
            match update {
                Update::Upsert(site) => { changed |= self.sites.get(&site.id) != Some(&site); self.sites.insert(site.id.clone(), site); }
                Update::Remove(id) => changed |= self.sites.remove(&id).is_some(),
                Update::Error(error) => { changed |= self.error.as_ref() != Some(&error); self.error = Some(error); }
            }
        }
        changed
    }

    pub fn sorted(&self) -> Vec<Site> {
        let mut sites: Vec<_> = self.sites.values().cloned().collect();
        sites.sort_by_key(|site| (site.name.to_lowercase(), site.secure));
        sites
    }
}

impl Drop for Discovery {
    fn drop(&mut self) { if let Some(daemon) = self.daemon.take() { let _ = daemon.shutdown(); } }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn live_events_add_update_and_remove_sites_without_restarting() {
        let (sender, receiver) = mpsc::channel();
        let mut discovery = Discovery { daemon: None, receiver, sites: BTreeMap::new(), error: None };
        let mut site = Site { id: "test._http._tcp.local.".into(), name: "Test".into(), hostname: "test.local".into(), url: "http://192.168.2.5/".into(), secure: false };
        sender.send(Update::Upsert(site.clone())).unwrap();
        assert!(discovery.poll());
        assert_eq!(discovery.sorted(), vec![site.clone()]);
        sender.send(Update::Upsert(site.clone())).unwrap();
        assert!(!discovery.poll());
        site.url = "http://192.168.2.6/".into();
        sender.send(Update::Upsert(site.clone())).unwrap();
        assert!(discovery.poll());
        assert_eq!(discovery.sorted(), vec![site.clone()]);
        sender.send(Update::Remove(site.id)).unwrap();
        assert!(discovery.poll());
        assert!(discovery.sorted().is_empty());
        assert!(!discovery.poll());
    }
    #[test]
    fn advertised_urls_keep_scheme_port_and_path() {
        assert_eq!(site_url(false, "192.168.2.5", 8080, "admin/?a=1").unwrap(), "http://192.168.2.5:8080/admin/?a=1");
        assert_eq!(site_url(true, "hub.local", 443, "/a%20b").unwrap(), "https://hub.local/a%20b");
        assert_eq!(site_url(false, "[fd00::1]", 80, "").unwrap(), "http://[fd00::1]/");
    }
    #[test]
    fn txt_path_cannot_redirect_authority() {
        for path in ["//other.example/", "https://other.example/", "/\\other.example/", "/%2Fother.example/"] {
            let url = url::Url::parse(&site_url(false, "192.168.2.5", 80, path).unwrap()).unwrap();
            assert_eq!(url.host_str(), Some("192.168.2.5"));
        }
        assert!(site_url(false, "router.local", 0, "/").is_err());
    }
}
