//! SigmaOS-tool-apis — freedesktop D-Bus activation service registry.
//!
//! Parses /usr/share/dbus-1/services/*.service and
//! /usr/share/dbus-1/system-services/*.service files:
//! Name=, Exec=, SystemdService=, SyslogIdentity=. Inspired by
//! dbus-daemon activation conventions.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq)]
pub struct ServiceFile {
    pub bus_name: String,
    pub exec: String,
    pub systemd_service: Option<String>,
    pub syslog_identity: Option<String>,
    pub path: PathBuf,
    pub system_bus: bool, // from system-services dir
}

/// Parse one .service file (INI-ish [D-BUS Service] section).
pub fn parse_service(path: &Path) -> Option<ServiceFile> {
    let text = std::fs::read_to_string(path).ok()?;
    let mut name = String::new();
    let mut exec = String::new();
    let mut systemd = None;
    let mut syslog = None;
    for raw in text.lines() {
        let l = raw.trim();
        if l.is_empty() || l.starts_with('#') || l.starts_with(';') {
            continue;
        }
        if l.starts_with('[') {
            continue;
        } // section header; keys are flat
        let Some((k, v)) = l.split_once('=') else {
            continue;
        };
        match k.trim() {
            "Name" => name = v.trim().to_string(),
            "Exec" => exec = v.trim().to_string(),
            "SystemdService" => systemd = Some(v.trim().to_string()),
            "SyslogIdentity" => syslog = Some(v.trim().to_string()),
            _ => {}
        }
    }
    if name.is_empty() && exec.is_empty() {
        return None;
    }
    Some(ServiceFile {
        bus_name: name,
        exec,
        systemd_service: systemd,
        syslog_identity: syslog,
        path: path.to_path_buf(),
        system_bus: path.to_string_lossy().contains("system-services"),
    })
}

/// Scan a services dir.
pub fn scan_dir(dir: &Path) -> Vec<ServiceFile> {
    let mut out = Vec::new();
    let Ok(rd) = std::fs::read_dir(dir) else {
        return out;
    };
    for e in rd.flatten() {
        let p = e.path();
        if p.extension().and_then(|x| x.to_str()) == Some("service") {
            if let Some(s) = parse_service(&p) {
                out.push(s);
            }
        }
    }
    out.sort_by(|a, b| a.bus_name.cmp(&b.bus_name));
    out
}

/// Index bus name → service file.
pub fn index(services: &[ServiceFile]) -> BTreeMap<String, &ServiceFile> {
    services.iter().map(|s| (s.bus_name.clone(), s)).collect()
}

/// Services with systemd activation (preferred over Exec=).
pub fn systemd_managed(services: &[ServiceFile]) -> Vec<&ServiceFile> {
    services
        .iter()
        .filter(|s| s.systemd_service.is_some())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn parses_service() {
        let d = std::env::temp_dir().join("ta-svc");
        fs::create_dir_all(&d).unwrap();
        let f = d.join("com.example.Test.service");
        fs::write(&f, "[D-BUS Service]\nName=com.example.Test\nExec=/usr/bin/testd\nSystemdService=testd.service\n").unwrap();
        let s = parse_service(&f).unwrap();
        assert_eq!(s.bus_name, "com.example.Test");
        assert_eq!(s.exec, "/usr/bin/testd");
        assert_eq!(s.systemd_service.as_deref(), Some("testd.service"));
        fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn scan_sorts() {
        let d = std::env::temp_dir().join("ta-scan");
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join("b.service"), "Name=b.x\nExec=/b\n").unwrap();
        fs::write(d.join("a.service"), "Name=a.x\nExec=/a\n").unwrap();
        let v = scan_dir(&d);
        assert_eq!(v[0].bus_name, "a.x");
        fs::remove_dir_all(&d).ok();
    }
}
