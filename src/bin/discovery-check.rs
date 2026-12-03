//! Headless LAN smoke check for containers and VMs. Never advertises a service.
use localsites::discovery::Discovery;
use std::time::{Duration, Instant};

fn main() {
    let mut args = std::env::args().skip(1);
    let mut seconds = 10u64;
    let mut expected = None;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--seconds" => seconds = args.next().and_then(|v| v.parse().ok())
                .filter(|v| (1..=120).contains(v)).unwrap_or_else(|| usage()),
            "--expect" => expected = Some(args.next().filter(|v| !v.is_empty()).unwrap_or_else(|| usage())),
            _ => usage(),
        }
    }
    let mut discovery = Discovery::new();
    let deadline = Instant::now() + Duration::from_secs(seconds);
    while Instant::now() < deadline {
        discovery.poll();
        if let Some(error) = &discovery.error {
            eprintln!("Discovery failed: {error}");
            std::process::exit(1);
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    discovery.poll();
    if let Some(error) = &discovery.error {
        eprintln!("Discovery failed: {error}");
        std::process::exit(1);
    }
    let sites = discovery.sorted();
    for site in &sites { println!("{}\t{}", site.name, site.url); }
    if let Some(name) = expected {
        if !sites.iter().any(|site| site.name == name) {
            eprintln!("Expected website {name:?} was not discovered in {seconds}s");
            std::process::exit(1);
        }
    }
    println!("Discovery completed: {} website(s).", sites.len());
    if sites.is_empty() { println!("No advertisements received; this does not prove LAN multicast works. Use --expect with a known service."); }
}

fn usage() -> ! {
    eprintln!("Usage: discovery-check [--seconds 1..120] [--expect <exact service name>]");
    std::process::exit(2)
}
