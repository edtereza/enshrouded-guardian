//! Replacement transaction and rollback. Only the selected Guardian DLL is changed.
use super::{common, windows};
use serde_json::{json, Value};
use std::{
    fs,
    io::{Read, Seek, SeekFrom},
    path::Path,
};
pub fn server_build(exe: &Path) -> Result<String, String> {
    let mut f = fs::File::open(exe).map_err(|e| e.to_string())?;
    let mut dos = [0u8; 64];
    f.read_exact(&mut dos).map_err(|e| e.to_string())?;
    if &dos[..2] != b"MZ" {
        return Err("Server is not PE".into());
    }
    let nt = u32::from_le_bytes(dos[60..64].try_into().unwrap());
    f.seek(SeekFrom::Start(u64::from(nt)))
        .map_err(|e| e.to_string())?;
    let mut pe = [0u8; 26];
    f.read_exact(&mut pe).map_err(|e| e.to_string())?;
    if &pe[..4] != b"PE\0\0" || pe[4..6] != [0x64, 0x86] || pe[24..26] != [0x0b, 0x02] {
        return Err("Expected AMD64 PE32+ server".into());
    }
    Ok(format!(
        "{:08x}",
        u32::from_le_bytes(pe[8..12].try_into().unwrap())
    ))
}
pub fn dll_valid(b: &[u8]) -> Result<(), String> {
    fn n16(b: &[u8], i: usize) -> Option<u16> {
        Some(u16::from_le_bytes(b.get(i..i + 2)?.try_into().ok()?))
    }
    fn n32(b: &[u8], i: usize) -> Option<usize> {
        Some(u32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?) as usize)
    }
    fn inspect(b: &[u8]) -> Option<()> {
        if b.get(..2)? != b"MZ" {
            return None;
        }
        let pe = n32(b, 60)?;
        if b.get(pe..pe + 4)? != b"PE\0\0"
            || n16(b, pe + 4)? != 0x8664
            || n16(b, pe + 24)? != 0x20b
            || n16(b, pe + 22)? & 0x2000 == 0
        {
            return None;
        }
        let count = n16(b, pe + 6)? as usize;
        if count == 0 || count > 96 {
            return None;
        }
        let sections = pe + 24 + n16(b, pe + 20)? as usize;
        let raw = |rva: usize| -> Option<usize> {
            for i in 0..count {
                let h = sections + i * 40;
                let start = n32(b, h + 12)?;
                let len = n32(b, h + 16)?;
                if rva >= start && rva - start < len {
                    return n32(b, h + 20)?.checked_add(rva - start);
                }
            }
            None
        };
        let export_rva = n32(b, pe + 24 + 112)?;
        let export_size = n32(b, pe + 24 + 116)?;
        let e = raw(export_rva)?;
        let names = n32(b, e + 24)?;
        if names > 100000 {
            return None;
        }
        let table = raw(n32(b, e + 32)?)?;
        let ords = raw(n32(b, e + 36)?)?;
        let funcs = raw(n32(b, e + 28)?)?;
        for i in 0..names {
            let name = raw(n32(b, table + i * 4)?)?;
            if b.get(name..name + 18)? == b"CreateModInstance\0" {
                let ord = n16(b, ords + i * 2)? as usize;
                if ord >= n32(b, e + 20)? {
                    return None;
                }
                let function = n32(b, funcs + ord * 4)?;
                if function == 0
                    || (export_rva..export_rva.checked_add(export_size)?).contains(&function)
                {
                    return None;
                }
                raw(function)?;
                return Some(());
            }
        }
        None
    }
    if b.len() > common::MAX_DLL || inspect(b).is_none() {
        Err("Downloaded file is not an AMD64 Shroudtopia DLL with CreateModInstance".into())
    } else {
        Ok(())
    }
}
#[derive(Clone)]
pub struct Plan {
    pub version: String,
    pub hash: String,
    pub bytes: Vec<u8>,
}
pub fn staged(root: &Path, current: &str, build: &str) -> Result<Plan, String> {
    let dir = root.join("guardian/updates");
    let pending: Value =
        serde_json::from_slice(&fs::read(dir.join("ready.json")).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
    let tag = pending["tag"].as_str().ok_or("Staged tag missing")?;
    let v = common::version(tag).ok_or("Invalid staged version")?;
    if v <= common::version(current).ok_or("Invalid current version")? {
        return Err("No newer staged version".into());
    }
    let stage = dir.join("staging").join(tag.trim_start_matches('v'));
    let manifest: Value = serde_json::from_slice(
        &fs::read(stage.join("guardian-update.json")).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    let hash = common::manifest(&manifest, tag, build, env!("CARGO_PKG_VERSION"))?;
    let bytes = fs::read(stage.join("guardian.dll")).map_err(|e| e.to_string())?;
    dll_valid(&bytes)?;
    if windows::sha256(&bytes)? != hash {
        return Err("Staged DLL checksum mismatch".into());
    }
    Ok(Plan {
        version: tag.trim_start_matches('v').to_owned(),
        hash,
        bytes,
    })
}
pub trait Host {
    fn stop(&mut self) -> Result<(), String>;
    fn start(&mut self) -> Result<(), String>;
    fn healthy(&mut self, version: &str) -> bool;
    fn log(&self, message: &str);
}
pub fn replace(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let temp = path.with_file_name(format!("guardian-{}.tmp", common::nonce()));
    fs::write(&temp, bytes).map_err(|e| e.to_string())?;
    if let Err(e) = fs::rename(&temp, path) {
        let _ = fs::remove_file(temp);
        return Err(e.to_string());
    }
    Ok(())
}
/// Backup before stopping. On failed startup, stop normally before restoring.
/// A stop failure never changes the loaded DLL and never invokes a forced kill.
pub fn deploy(
    root: &Path,
    dll: &Path,
    plan: &Plan,
    old_version: &str,
    host: &mut impl Host,
) -> Result<bool, String> {
    let dir = root.join("guardian/updates");
    let backup = dir.join("backups").join(common::nonce());
    fs::create_dir_all(&backup).map_err(|e| e.to_string())?;
    let old = fs::read(dll).map_err(|e| e.to_string())?;
    let old_hash = windows::sha256(&old)?;
    let backup_dll = backup.join("guardian.dll");
    fs::write(&backup_dll, &old).map_err(|e| e.to_string())?;
    if windows::sha256(&fs::read(&backup_dll).map_err(|e| e.to_string())?)? != old_hash {
        return Err("Backup checksum mismatch".into());
    }
    let transaction = dir.join("transaction.json");
    common::atomic_json(
        &transaction,
        &json!({"version":plan.version,"oldVersion":old_version,"hash":plan.hash,"backup":backup_dll,"backupHash":old_hash,"state":"prepared"}),
    )?;
    if let Err(e) = host.stop() {
        let _ = fs::remove_file(&transaction);
        return Err(e);
    }
    if windows::sha256(&fs::read(dll).map_err(|e| e.to_string())?)? != old_hash {
        host.start()?;
        return Err("DLL changed externally; update canceled".into());
    }
    if let Err(e) = replace(dll, &plan.bytes) {
        host.start()?;
        return Err(format!(
            "Update replacement failed; original server restarted: {e}"
        ));
    }
    let _ = common::atomic_json(
        &transaction,
        &json!({"version":plan.version,"oldVersion":old_version,"hash":plan.hash,"backup":backup_dll,"backupHash":old_hash,"state":"installed"}),
    );
    let started = host.start();
    if started.is_ok() && host.healthy(&plan.version) {
        let _ = fs::remove_file(&transaction);
        let _ = fs::remove_file(dir.join("ready.json"));
        host.log("Update committed: new Guardian version and installed hooks confirmed.");
        return Ok(true);
    }
    host.log("Updated server did not report healthy Guardian hooks; attempting graceful rollback.");
    if started.is_ok() {
        host.stop()
            .map_err(|e| format!("Rollback pending: cannot stop unhealthy server safely: {e}"))?;
    }
    if windows::sha256(&fs::read(dll).map_err(|e| e.to_string())?)? != plan.hash {
        return Err("Rollback refused: installed DLL changed externally".into());
    }
    replace(dll, &old)?;
    host.start()?;
    if !host.healthy(old_version) {
        return Err("Previous DLL restored, but server health could not be confirmed".into());
    }
    fs::create_dir_all(dir.join("failed")).map_err(|e| e.to_string())?;
    common::atomic_json(
        &dir.join("failed").join(format!("{}.json", plan.version)),
        &json!({"version":plan.version,"reason":"startup health check failed"}),
    )?;
    let _ = fs::remove_file(&transaction);
    host.log("Rollback complete; failed version will not be retried automatically.");
    Ok(false)
}
#[cfg(test)]
mod tests {
    use super::*;
    struct Fake {
        stops: usize,
        starts: usize,
        stop_ok: bool,
        health: Vec<bool>,
        stop_limit: Option<usize>,
    }
    impl Host for Fake {
        fn stop(&mut self) -> Result<(), String> {
            self.stops += 1;
            if self.stop_ok && self.stop_limit.is_none_or(|max| self.stops <= max) {
                Ok(())
            } else {
                Err("no graceful stop".into())
            }
        }
        fn start(&mut self) -> Result<(), String> {
            self.starts += 1;
            Ok(())
        }
        fn healthy(&mut self, _: &str) -> bool {
            self.health.remove(0)
        }
        fn log(&self, _: &str) {}
    }
    #[test]
    fn stop_failure_does_not_replace_dll_and_health_failure_rolls_back() {
        let root = std::env::temp_dir().join(common::nonce());
        fs::create_dir_all(root.join("guardian/updates")).unwrap();
        let dll = root.join("guardian.dll");
        fs::write(&dll, b"original").unwrap();
        let p = Plan {
            version: "3.2.1".into(),
            hash: windows::sha256(b"new").unwrap(),
            bytes: b"new".to_vec(),
        };
        let mut h = Fake {
            stops: 0,
            starts: 0,
            stop_ok: false,
            health: vec![],
            stop_limit: None,
        };
        assert!(deploy(&root, &dll, &p, "3.2.0", &mut h).is_err());
        assert_eq!(fs::read(&dll).unwrap(), b"original");
        assert_eq!(h.starts, 0);
        h.stop_ok = true;
        h.health = vec![false, true];
        assert!(!deploy(&root, &dll, &p, "3.2.0", &mut h).unwrap());
        assert_eq!(fs::read(&dll).unwrap(), b"original");
        assert_eq!(h.starts, 2);
        assert!(root.join("guardian/updates/failed/3.2.1.json").is_file());
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn rollback_never_overwrites_a_running_unhealthy_server() {
        let root = std::env::temp_dir().join(common::nonce());
        fs::create_dir_all(root.join("guardian/updates")).unwrap();
        let dll = root.join("guardian.dll");
        fs::write(&dll, b"original").unwrap();
        let p = Plan {
            version: "3.2.1".into(),
            hash: windows::sha256(b"new").unwrap(),
            bytes: b"new".to_vec(),
        };
        let mut h = Fake {
            stops: 0,
            starts: 0,
            stop_ok: true,
            health: vec![false],
            stop_limit: Some(1),
        };
        assert!(deploy(&root, &dll, &p, "3.2.0", &mut h).is_err());
        assert_eq!(fs::read(&dll).unwrap(), b"new");
        assert_eq!(h.starts, 1);
        assert!(root.join("guardian/updates/transaction.json").is_file());
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn valid_export_table_is_required_and_machine_must_be_amd64() {
        fn put16(b: &mut [u8], o: usize, v: u16) {
            b[o..o + 2].copy_from_slice(&v.to_le_bytes());
        }
        fn put32(b: &mut [u8], o: usize, v: u32) {
            b[o..o + 4].copy_from_slice(&v.to_le_bytes());
        }
        let mut b = vec![0u8; 0x600];
        b[..2].copy_from_slice(b"MZ");
        put32(&mut b, 60, 0x80);
        b[0x80..0x84].copy_from_slice(b"PE\0\0");
        put16(&mut b, 0x84, 0x8664);
        put16(&mut b, 0x86, 1);
        put16(&mut b, 0x94, 0xf0);
        put16(&mut b, 0x96, 0x2000);
        put16(&mut b, 0x98, 0x20b);
        put32(&mut b, 0x108, 0x1000);
        put32(&mut b, 0x10c, 0x100);
        put32(&mut b, 0x194, 0x1000);
        put32(&mut b, 0x198, 0x400);
        put32(&mut b, 0x19c, 0x200);
        put32(&mut b, 0x214, 1);
        put32(&mut b, 0x218, 1);
        put32(&mut b, 0x21c, 0x1050);
        put32(&mut b, 0x220, 0x1060);
        put32(&mut b, 0x224, 0x1070);
        put32(&mut b, 0x250, 0x1200);
        put32(&mut b, 0x260, 0x1080);
        b[0x280..0x292].copy_from_slice(b"CreateModInstance\0");
        b[0x400] = 0xc3;
        assert!(dll_valid(&b).is_ok());
        put16(&mut b, 0x84, 0x14c);
        assert!(dll_valid(&b).is_err());
    }
    #[test]
    fn dll_validation_rejects_text_and_other_executables() {
        assert!(dll_valid(b"CreateModInstance").is_err());
        assert!(dll_valid(&vec![0; 512]).is_err());
    }
}
