//! DLL side of the companion updater. It never stops or replaces the running server.
use crate::{
    logging,
    updater_common::{self, Config},
};
use serde_json::json;
use std::{
    path::PathBuf,
    sync::{Mutex, Once},
    time::{Duration, Instant},
};
/// Report settings synchronously after Mode so the startup order is deterministic.
pub fn log_startup_settings() {
    match Config::load(&logging::raiz()) {
        Ok(config) => {
            let status = |enabled| if enabled { "ENABLED" } else { "DISABLED" };
            let enabled = config.enabled && cfg!(feature = "shroudtopia");
            logging::log(&format!("Auto update: {}. Auto download: {}.",
                status(enabled && config.download && config.restart),
                status(enabled && config.download)));
        }
        Err(error) => logging::log(&format!("Auto update: UNAVAILABLE. Auto download: UNAVAILABLE. Invalid updater configuration: {error}")),
    }
}
#[cfg(feature = "shroudtopia")]
pub fn start() {
    static START: Once = Once::new();
    START.call_once(|| {
        std::thread::spawn(|| {
            if let Err(e) = launch() {
                logging::log(&format!("Updater unavailable: {e}"));
            }
        });
    });
}
#[cfg(not(feature = "shroudtopia"))]
pub fn start() {
    logging::log_arquivo("Companion updater is available for the Shroudtopia/Kiln adapter only.");
}
#[cfg(feature = "shroudtopia")]
fn launch() -> Result<(), String> {
    use std::os::windows::{ffi::OsStringExt, process::CommandExt};
    use windows_sys::Win32::{
        Foundation::FILETIME,
        System::{LibraryLoader::*, Threading::*},
    };
    let root = logging::raiz();
    let config = Config::load(&root)?;
    if !config.enabled {
        return Ok(());
    }
    let exe = root.join("enshrouded_updater-guardian.exe");
    if !exe.is_file() {
        return Err("enshrouded_updater-guardian.exe is missing beside the server executable".into());
    }
    let mut module = std::ptr::null_mut();
    let mut path = vec![0u16; 32768];
    let creation = unsafe {
        if GetModuleHandleExW(
            GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
            launch as *const () as *const u16,
            &mut module,
        ) == 0
        {
            return Err(std::io::Error::last_os_error().to_string());
        }
        let n = GetModuleFileNameW(module, path.as_mut_ptr(), path.len() as u32);
        if n == 0 || n as usize >= path.len() {
            return Err("Could not resolve loaded Guardian DLL path".into());
        }
        path.truncate(n as usize);
        let mut created: FILETIME = std::mem::zeroed();
        let mut exit: FILETIME = std::mem::zeroed();
        let mut kernel: FILETIME = std::mem::zeroed();
        let mut user: FILETIME = std::mem::zeroed();
        if GetProcessTimes(
            GetCurrentProcess(),
            &mut created,
            &mut exit,
            &mut kernel,
            &mut user,
        ) == 0
        {
            return Err("Could not identify server process creation time".into());
        }
        (u64::from(created.dwHighDateTime) << 32) | u64::from(created.dwLowDateTime)
    };
    let dll = PathBuf::from(std::ffi::OsString::from_wide(&path));
    let mut command = std::process::Command::new(exe);
    command
        .creation_flags(CREATE_NO_WINDOW)
        .current_dir(&root)
        .args([
            "--monitor",
            "--pid",
            &std::process::id().to_string(),
            "--created",
            &creation.to_string(),
            "--version",
            env!("CARGO_PKG_VERSION"),
        ])
        .arg("--root")
        .arg(&root)
        .arg("--dll")
        .arg(dll)
        .arg("--server")
        .arg(std::env::current_exe().map_err(|e| e.to_string())?);
    for arg in std::env::args_os().skip(1) {
        command.arg("--arg").arg(arg);
    }
    command.spawn().map_err(|e| e.to_string())?;
    logging::log_arquivo("Guardian Updater launched without a window; downloads and automatic restarts follow guardian.json updates settings.");
    Ok(())
}
fn process_creation() -> u64 {
    unsafe {
        use windows_sys::Win32::{Foundation::FILETIME, System::Threading::*};
        let mut a: FILETIME = std::mem::zeroed();
        let mut b = a;
        let mut c = a;
        let mut d = a;
        if GetProcessTimes(GetCurrentProcess(), &mut a, &mut b, &mut c, &mut d) == 0 {
            return 0;
        }
        (u64::from(a.dwHighDateTime) << 32) | u64::from(a.dwLowDateTime)
    }
}
pub fn healthy(chat_ready: bool) {
    let root = logging::dados().join("updates");
    if let Err(e)=std::fs::create_dir_all(&root).map_err(|e|e.to_string()).and_then(|_|updater_common::atomic_json(&root.join("health.json"),&json!({"pid":std::process::id(),"version":env!("CARGO_PKG_VERSION"),"status":"ready","serverCreated":process_creation(),"protocol":updater_common::PROTOCOL,"chatReady":chat_ready,"updatedAt":logging::agora()}))){logging::log(&format!("Could not write updater health record: {e}"));}
}
pub fn announcement() -> Option<(String, String)> {
    static LAST: Mutex<Option<Instant>> = Mutex::new(None);
    let mut last = LAST.lock().ok()?;
    if last.is_some_and(|t| t.elapsed() < Duration::from_secs(1)) {
        return None;
    }
    *last = Some(Instant::now());
    let path = logging::dados().join("updates/announcement.json");
    let bytes = std::fs::read(&path).ok()?;
    if bytes.len() > 4096 {
        return None;
    }
    let v: serde_json::Value = serde_json::from_slice(&bytes).ok()?;
    if v["pid"].as_u64() != Some(u64::from(std::process::id())) {
        return None;
    }
    let id = v["id"].as_str()?.to_owned();
    let ack = logging::dados().join("updates/announcement-ack.json");
    if std::fs::read(&ack)
        .ok()
        .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok())
        .is_some_and(|a| a["id"] == id)
    {
        return None;
    }
    let message = v["message"].as_str()?;
    if message.len() > 768 || message.chars().any(char::is_control) {
        return None;
    }
    Some((id, message.to_owned()))
}
pub fn acknowledge(id: &str) {
    let _ = updater_common::atomic_json(
        &logging::dados().join("updates/announcement-ack.json"),
        &json!({"id":id,"pid":std::process::id()}),
    );
}
