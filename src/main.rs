use std::path::Path;
use tool_apis::*;

fn main() {
    let session = scan_dir(Path::new("/usr/share/dbus-1/services"));
    let system = scan_dir(Path::new("/usr/share/dbus-1/system-services"));
    let mut all: Vec<ServiceFile> = session.clone();
    all.extend(system.iter().cloned());
    let sd = systemd_managed(&all);
    println!(
        "dbus services: {} session + {} system = {}",
        session.len(),
        system.len(),
        all.len()
    );
    println!("systemd-managed: {}", sd.len());
    for s in all.iter().take(15) {
        println!(
            "  {} [{}]{}",
            s.bus_name,
            if s.system_bus { "system" } else { "session" },
            s.systemd_service
                .as_ref()
                .map(|x| format!(" -> {x}"))
                .unwrap_or_default()
        );
    }
    // duplicate bus names across dirs
    let mut seen = std::collections::BTreeMap::new();
    for s in &all {
        seen.entry(s.bus_name.clone()).or_insert(0);
        *seen.get_mut(&s.bus_name).unwrap() += 1;
    }
    let dups: Vec<_> = seen.iter().filter(|(_, n)| **n > 1).collect();
    println!("duplicate bus names: {}", dups.len());
    for (n, c) in dups.iter().take(5) {
        println!("  {n} x{c}");
    }
}
