#![allow(dead_code)] // Shared by the DLL and companion, which use different entry points.
//! Shared configuration and release validation. No process control in this module.
use serde_json::{json, Value};
use std::{
    fs,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};
pub const PROTOCOL: u64 = 1;
pub const REPOSITORY: &str = "edtereza/enshrouded-guardian";
pub const MAX_DLL: usize = 64 * 1024 * 1024;
#[derive(Clone, Debug)]
pub struct Config {
    pub enabled: bool,
    pub download: bool,
    pub restart: bool,
    pub interval_minutes: u64,
    pub countdown_seconds: u64,
    pub shutdown_seconds: u64,
    pub health_seconds: u64,
    pub minimum_uptime_seconds: u64,
    pub require_announcement: bool,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            enabled: true,
            download: false,
            restart: false,
            interval_minutes: 60,
            countdown_seconds: 30,
            shutdown_seconds: 120,
            health_seconds: 180,
            minimum_uptime_seconds: 300,
            require_announcement: true,
        }
    }
}
impl Config {
    pub fn parse(root: &Value) -> Result<Self, String> {
        if !root.is_object() {
            return Err("guardian.json must be an object".into());
        }
        let Some(v) = root.get("updates") else {
            return Ok(Self::default());
        };
        if !v.is_object() {
            return Err("updates must be an object".into());
        }
        let flag = |name: &str, default| match v.get(name) {
            None => Ok(default),
            Some(Value::Bool(b)) => Ok(*b),
            _ => Err(format!("updates.{name} must be boolean")),
        };
        let number = |name: &str, default, min, max| match v.get(name) {
            None => Ok(default),
            Some(n) => n
                .as_u64()
                .filter(|n| (min..=max).contains(n))
                .ok_or_else(|| format!("updates.{name} must be {min}..{max}")),
        };
        let c = Self {
            enabled: flag("enabled", true)?,
            download: flag("downloadAutomatically", false)?,
            restart: flag("restartAutomatically", false)?,
            interval_minutes: number("checkIntervalMinutes", 60, 1, 1440)?,
            countdown_seconds: number("countdownSeconds", 30, 5, 3600)?,
            shutdown_seconds: number("shutdownTimeoutSeconds", 120, 10, 600)?,
            health_seconds: number("startupTimeoutSeconds", 180, 10, 900)?,
            minimum_uptime_seconds: number("minimumUptimeSeconds", 300, 0, 86400)?,
            require_announcement: flag("requireAnnouncement", true)?,
        };
        if c.restart && !c.download {
            return Err("restartAutomatically requires downloadAutomatically".into());
        }
        Ok(c)
    }
    pub fn load(root: &Path) -> Result<Self, String> {
        let p = root.join("guardian.json");
        match fs::read(&p) {
            Ok(b) => Self::parse(&serde_json::from_slice::<Value>(&b).map_err(|e| e.to_string())?),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e.to_string()),
        }
    }
    pub fn defaults_json() -> Value {
        json!({"enabled":true,"downloadAutomatically":false,"restartAutomatically":false,
            "checkIntervalMinutes":60,"countdownSeconds":30,"shutdownTimeoutSeconds":120,
            "startupTimeoutSeconds":180,"minimumUptimeSeconds":300,"requireAnnouncement":true})
    }
}
pub fn version(s: &str) -> Option<[u32; 3]> {
    let s = s.strip_prefix('v').unwrap_or(s);
    let parts: Vec<_> = s.split('.').collect();
    if parts.len() != 3 {
        return None;
    }
    let mut out = [0; 3];
    for (i, p) in parts.iter().enumerate() {
        if p.is_empty()
            || (p.len() > 1 && p.starts_with('0'))
            || !p.bytes().all(|b| b.is_ascii_digit())
        {
            return None;
        }
        out[i] = p.parse().ok()?;
    }
    Some(out)
}
pub fn release_asset(release: &Value, name: &str, tag: &str) -> Result<String, String> {
    if release["draft"] != false || release["prerelease"] != false || release["tag_name"] != tag {
        return Err("Only stable published releases are accepted".into());
    }
    if version(tag).is_none() {
        return Err("Invalid release version".into());
    }
    let expected = format!("https://github.com/{REPOSITORY}/releases/download/{tag}/{name}");
    let assets = release["assets"]
        .as_array()
        .ok_or("Release assets missing")?;
    let hits: Vec<_> = assets.iter().filter(|a| a["name"] == name).collect();
    if hits.len() != 1 || hits[0]["browser_download_url"] != expected {
        return Err(format!("Missing or unexpected release asset: {name}"));
    }
    Ok(expected)
}
pub fn manifest(
    v: &Value,
    tag: &str,
    build: &str,
    updater_version: &str,
) -> Result<String, String> {
    let release_version = tag.strip_prefix('v').unwrap_or(tag);
    if v["protocol"] != PROTOCOL
        || v["version"] != release_version
        || v["loader"] != "shroudtopia"
        || v["dll"] != "guardian.dll"
    {
        return Err("Update manifest version/protocol/loader mismatch".into());
    }
    let minimum = v["minimumUpdaterVersion"]
        .as_str()
        .and_then(version)
        .ok_or("Missing updater minimum version")?;
    if version(updater_version).ok_or("Invalid updater version")? < minimum {
        return Err("Update the companion application manually before this release".into());
    }
    if !v["serverBuilds"]
        .as_array()
        .is_some_and(|a| a.iter().any(|n| n.as_str() == Some(build)))
    {
        return Err(format!("Release does not declare server build {build}"));
    }
    let hash = v["sha256"].as_str().ok_or("Missing DLL checksum")?;
    if hash.len() != 64 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("Invalid DLL checksum".into());
    }
    Ok(hash.to_ascii_lowercase())
}
pub fn nonce() -> String {
    format!(
        "{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    )
}
pub fn atomic_json(path: &Path, v: &Value) -> Result<(), String> {
    let temp = path.with_extension(format!("{}.tmp", nonce()));
    fs::write(
        &temp,
        serde_json::to_vec_pretty(v).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    if let Err(e) = fs::rename(&temp, path) {
        let _ = fs::remove_file(&temp);
        return Err(e.to_string());
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn distributed_defaults_match_safe_runtime_defaults() {
        let sample: Value =
            serde_json::from_str(include_str!("../../templates/guardian.example.json")).unwrap();
        assert_eq!(sample["updates"], Config::defaults_json());
        let c = Config::parse(&sample).unwrap();
        assert!(!c.download && !c.restart);
    }
    #[test]
    fn defaults_never_download_or_restart_and_invalid_values_fail_closed() {
        let c = Config::parse(&json!({})).unwrap();
        assert!(c.enabled);
        assert!(!c.download && !c.restart);
        for v in [
            json!({"updates":true}),
            json!({"updates":{"enabled":"true"}}),
            json!({"updates":{"restartAutomatically":true}}),
            json!({"updates":{"shutdownTimeoutSeconds":0}}),
        ] {
            assert!(Config::parse(&v).is_err());
        }
    }
    #[test]
    fn only_strict_stable_versions_and_official_assets() {
        assert!(version("v3.2.0") > version("3.1.3"));
        for v in ["3.2", "3.2.0-beta", "3.02.0", "3.2.0/path", "3.2.0.1"] {
            assert!(version(v).is_none());
        }
        let r = json!({"draft":false,"prerelease":false,"tag_name":"v3.2.0","assets":[{"name":"guardian.dll","browser_download_url":"https://example.org/guardian.dll"}]});
        assert!(release_asset(&r, "guardian.dll", "v3.2.0").is_err());
    }
    #[test]
    fn manifest_requires_build_and_supported_protocol() {
        let mut v = json!({"protocol":1,"version":"3.2.0","loader":"shroudtopia","dll":"guardian.dll","minimumUpdaterVersion":"3.2.0","serverBuilds":["6b0e847b"],"sha256":"a".repeat(64)});
        assert!(manifest(&v, "v3.2.0", "6b0e847b", "3.2.0").is_ok());
        assert!(manifest(&v, "v3.2.0", "other", "3.2.0").is_err());
        assert!(manifest(&v, "v3.2.0", "6b0e847b", "3.1.0").is_err());
        v["protocol"] = json!(2);
        assert!(manifest(&v, "v3.2.0", "6b0e847b", "3.2.0").is_err());
    }
}
