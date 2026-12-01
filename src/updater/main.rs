#![cfg_attr(not(test), windows_subsystem = "windows")]
#[path = "common.rs"]
mod common;
#[path = "engine.rs"]
mod engine;
#[path = "http.rs"]
mod http;
#[path = "windows.rs"]
mod windows;
use common::{atomic_json, nonce, Config};
use engine::Host;
use serde_json::{json, Value};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
fn log(root: &Path, message: &str) {
    let _ = fs::create_dir_all(root.join("guardian"));
    let config = fs::read(root.join("enshrouded_server.json"))
        .ok()
        .and_then(|b| serde_json::from_slice::<Value>(&b).ok());
    let directory = config
        .as_ref()
        .and_then(|v| v["logDirectory"].as_str())
        .unwrap_or("./logs");
    for (path, create) in [
        (root.join("guardian/updater.log"), true),
        (root.join("guardian/guardian.log"), true),
        (root.join(directory).join("enshrouded_server.log"), false),
    ] {
        if let Ok(mut f) = fs::OpenOptions::new()
            .create(create)
            .append(true)
            .open(path)
        {
            let stamp = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs();
            let _ = writeln!(f, "[Guardian Updater] {stamp} {message}");
        }
    }
}
fn read_json(path: &Path) -> Option<Value> {
    let b = fs::read(path).ok()?;
    if b.len() > 4 * 1024 * 1024 {
        return None;
    }
    serde_json::from_slice(&b).ok()
}
struct Supervisor {
    root: PathBuf,
    exe: PathBuf,
    args: Vec<String>,
    process: windows::Process,
    config: Config,
}
impl Host for Supervisor {
    fn stop(&mut self) -> Result<(), String> {
        self.process.graceful_stop(self.config.shutdown_seconds)
    }
    fn start(&mut self) -> Result<(), String> {
        self.process = windows::launch(&self.exe, &self.args, &self.root)?;
        Ok(())
    }
    fn healthy(&mut self, version: &str) -> bool {
        let Ok(created) = windows::created(self.process.handle) else {
            return false;
        };
        let start = Instant::now();
        while self.process.running()
            && start.elapsed() < Duration::from_secs(self.config.health_seconds)
        {
            if read_json(&self.root.join("guardian/updates/health.json")).is_some_and(|v| {
                v["pid"] == self.process.pid
                    && v["version"] == version
                    && v["status"] == "ready"
                    && v["serverCreated"] == created
            }) {
                return true;
            }
            std::thread::sleep(Duration::from_millis(500));
        }
        false
    }
    fn log(&self, message: &str) {
        log(&self.root, message);
    }
}
fn download(host: &Supervisor, current: &str, fetch: bool) -> Result<Option<String>, String> {
    let bytes = http::get(
        "https://api.github.com/repos/edtereza/enshrouded-guardian/releases/latest",
        4 * 1024 * 1024,
        || host.process.running(),
    )?;
    let release: Value = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    let tag = release["tag_name"]
        .as_str()
        .ok_or("Latest release has no version")?;
    if common::version(tag).ok_or("Latest release is not a strict stable version")?
        <= common::version(current).ok_or("Invalid current version")?
    {
        return Ok(None);
    }
    if !fetch {
        host.log(&format!("New Guardian release available: {tag}; automatic downloading remains disabled unless configured."));
        return Ok(Some(tag.into()));
    }
    let manifest_url = common::release_asset(&release, "guardian-update.json", tag)?;
    let mbytes = http::get(&manifest_url, 1024 * 1024, || host.process.running())?;
    let manifest: Value = serde_json::from_slice(&mbytes).map_err(|e| e.to_string())?;
    let build = engine::server_build(&host.exe)?;
    let hash = common::manifest(&manifest, tag, &build, env!("CARGO_PKG_VERSION"))?;
    let dll_url = common::release_asset(&release, "guardian.dll", tag)?;
    let dll = http::get(&dll_url, common::MAX_DLL, || host.process.running())?;
    engine::dll_valid(&dll)?;
    if windows::sha256(&dll)? != hash {
        return Err("Downloaded DLL checksum mismatch".into());
    }
    let dir = host.root.join("guardian/updates");
    let stage = dir.join("staging").join(tag.trim_start_matches('v'));
    fs::create_dir_all(&stage).map_err(|e| e.to_string())?;
    engine::replace(&stage.join("guardian.dll"), &dll)?;
    atomic_json(&stage.join("guardian-update.json"), &manifest)?;
    atomic_json(&dir.join("ready.json"), &json!({"tag":tag,"sha256":hash}))?;
    host.log(&format!(
        "Validated Guardian {tag} staged for server build {build}; running DLL unchanged."
    ));
    Ok(Some(tag.into()))
}
fn notify_and_wait(host: &Supervisor) -> Result<(), String> {
    if host.config.require_announcement {
        let health = read_json(&host.root.join("guardian/updates/health.json"))
            .ok_or("No Guardian health record; restart canceled")?;
        if health["pid"] != host.process.pid
            || health["chatReady"] != true
            || health["serverCreated"] != windows::created(host.process.handle)?
        {
            return Err("Guardian game-thread announcement hook unavailable; restart canceled (requireAnnouncement=true)".into());
        }
    }
    let id = nonce();
    let dir = host.root.join("guardian/updates");
    atomic_json(
        &dir.join("announcement.json"),
        &json!({"id":id,"pid":host.process.pid,"message":format!("[Guardian] Atualizacao em {} segundos. Reconecte apos reiniciar. / Update in {} seconds. Reconnect after restart.",host.config.countdown_seconds,host.config.countdown_seconds)}),
    )?;
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(host.config.countdown_seconds) {
        if !host.process.running() {
            return Err("Server exited during the countdown; no restart requested".into());
        }
        if !Config::load(&host.root)?.enabled {
            return Err("Updater disabled during countdown; restart canceled".into());
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    if host.config.require_announcement
        && !read_json(&dir.join("announcement-ack.json"))
            .is_some_and(|v| v["id"] == id && v["pid"] == host.process.pid)
    {
        return Err("Announcement was not acknowledged; restart canceled".into());
    }
    Ok(())
}
fn perform(
    host: &mut Supervisor,
    dll: &Path,
    current: &mut String,
    manual: bool,
    startup: bool,
) -> Result<(), String> {
    let build = engine::server_build(&host.exe)?;
    let plan = engine::staged(&host.root, current, &build)?;
    if !manual
        && host
            .root
            .join("guardian/updates/failed")
            .join(format!("{}.json", plan.version))
            .exists()
    {
        return Err("This release failed before; automatic retry blocked".into());
    }
    if startup {
        log(&host.root, &format!("Startup update: applying Guardian {} -> {} without an in-game announcement or countdown.", current, plan.version));
        let event = json!({"kind":"startup_update","updatedAtUnix":SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs(),"pid":host.process.pid,"fromVersion":current,"toVersion":plan.version,"announcement":false});
        if let Ok(mut f) = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(host.root.join("guardian/events.jsonl"))
        {
            let _ = writeln!(f, "{event}");
        }
    } else {
        notify_and_wait(host)?;
    }
    let fresh = Config::load(&host.root)?;
    if !fresh.enabled || (!manual && !fresh.restart) {
        return Err("Update canceled by current configuration".into());
    }
    let root = host.root.clone();
    let result = engine::deploy(&root, dll, &plan, current, host)?;
    if result {
        *current = plan.version;
    }
    Ok(())
}
/// Resume only this updater's interrupted transaction. Never change a live DLL.
fn recover(host: &mut Supervisor, dll: &Path, current: &mut String) -> Result<(), String> {
    let path = host.root.join("guardian/updates/transaction.json");
    let Some(t) = read_json(&path) else {
        return Ok(());
    };
    let wanted = t["version"]
        .as_str()
        .ok_or("Interrupted transaction version missing")?;
    if current == wanted && host.healthy(wanted) {
        *current = wanted.into();
        fs::remove_file(path).map_err(|e| e.to_string())?;
        host.log("Interrupted update recovered: healthy new Guardian confirmed.");
        return Ok(());
    }
    let old = t["oldVersion"]
        .as_str()
        .ok_or("Interrupted transaction old version missing")?;
    if current == old && host.healthy(old) {
        fs::remove_file(path).map_err(|e| e.to_string())?;
        return Ok(());
    }
    let backup = PathBuf::from(t["backup"].as_str().ok_or("Backup path missing")?);
    let safe = windows::canonical(&backup)?
        .starts_with(&(windows::canonical(&host.root.join("guardian/updates/backups"))? + "\\"));
    if !safe || backup.file_name().and_then(|s| s.to_str()) != Some("guardian.dll") {
        return Err("Interrupted update has an unsafe backup path".into());
    }
    let bytes = fs::read(&backup).map_err(|e| e.to_string())?;
    if Some(windows::sha256(&bytes)?.as_str()) != t["backupHash"].as_str() {
        return Err("Interrupted update backup checksum mismatch".into());
    }
    host.stop()?;
    let installed = windows::sha256(&fs::read(dll).map_err(|e| e.to_string())?)?;
    if t["hash"] != installed && t["backupHash"] != installed {
        host.start()?;
        return Err("Interrupted recovery found an externally changed DLL".into());
    }
    engine::replace(dll, &bytes)?;
    host.start()?;
    if !host.healthy(old) {
        return Err("Recovery restored previous DLL; server health not confirmed".into());
    }
    *current = old.into();
    fs::create_dir_all(host.root.join("guardian/updates/failed")).map_err(|e| e.to_string())?;
    if common::version(wanted).is_some() {
        atomic_json(
            &host
                .root
                .join("guardian/updates/failed")
                .join(format!("{wanted}.json")),
            &json!({"reason":"interrupted update recovery"}),
        )?;
    }
    fs::remove_file(path).map_err(|e| e.to_string())?;
    host.log("Interrupted update rolled back safely.");
    Ok(())
}
fn run() -> Result<(), String> {
    let mut root = std::env::current_exe()
        .map_err(|e| e.to_string())?
        .parent()
        .ok_or("Updater has no parent directory")?
        .to_path_buf();
    let mut pid = 0;
    let mut creation = 0;
    let mut current = String::new();
    let mut dll = None;
    let mut server = None;
    let mut server_args = Vec::new();
    let mut request = None;
    let mut monitor = false;
    let args: Vec<_> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        let key = &args[i];
        if key == "--monitor" {
            monitor = true;
            i += 1;
            continue;
        }
        let value = args
            .get(i + 1)
            .ok_or_else(|| format!("Missing value for {key}"))?;
        match key.as_str() {
            "--root" => root = PathBuf::from(value),
            "--pid" => pid = value.parse().map_err(|_| "Invalid PID")?,
            "--created" => creation = value.parse().map_err(|_| "Invalid process creation time")?,
            "--version" => current = value.clone(),
            "--dll" => dll = Some(PathBuf::from(value)),
            "--server" => server = Some(PathBuf::from(value)),
            "--arg" => server_args.push(value.clone()),
            "--request" => request = Some(value.clone()),
            _ => return Err(format!("Unknown updater argument {key}")),
        }
        i += 2;
    }
    let dir = root.join("guardian/updates");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    if let Some(action) = request {
        if !matches!(action.as_str(), "check" | "update" | "apply") {
            return Err("Request must be check, update or apply".into());
        }
        let status =
            read_json(&dir.join("status.json")).ok_or("Updater is not monitoring a server")?;
        if status["status"] != "monitoring" {
            return Err("Updater is not monitoring a running server".into());
        }
        atomic_json(
            &dir.join("request.json"),
            &json!({"id":nonce(),"pid":status["pid"],"serverCreated":status["serverCreated"],"action":action}),
        )?;
        return Ok(());
    }
    if !monitor {
        return Err("Start automatically through Guardian, or use --request check/update/apply [--root SERVER_FOLDER]".into());
    }
    let Some(_lock) = windows::Lock::acquire(&root)? else {
        return Ok(());
    };
    let server = server.ok_or("Missing server executable")?;
    let dll = dll.ok_or("Missing Guardian DLL")?;
    if windows::canonical(&server)? != windows::canonical(&root.join("enshrouded_server.exe"))?
        || windows::canonical(&dll)? != windows::canonical(&root.join("mods/guardian.dll"))?
    {
        return Err(
            "Updater requires the server exe and mods/guardian.dll in this server directory".into(),
        );
    }
    if common::version(&current).is_none() {
        return Err("Invalid running Guardian version".into());
    }
    let config = Config::load(&root)?;
    if !config.enabled {
        return Ok(());
    }
    let process = windows::Process::open(pid, &server, creation)?;
    let mut host = Supervisor {
        root: root.clone(),
        exe: server,
        args: server_args,
        process,
        config,
    };
    log(
        &root,
        &format!(
            "Updater {} monitoring server PID {pid}; no window. Automatic download={}, restart={}.",
            env!("CARGO_PKG_VERSION"),
            host.config.download,
            host.config.restart
        ),
    );
    if let Err(e) = recover(&mut host, &dll, &mut current) {
        log(
            &root,
            &format!("Recovery blocked: {e}. No automatic update will run."),
        );
        while host.process.running() {
            std::thread::sleep(Duration::from_secs(1));
        }
        return Ok(());
    }
    // Only the initial startup pass bypasses the normal uptime delay.
    let mut startup_pending = host.config.download && host.config.restart;
    let mut last_status = None;
    let mut last_apply = None;
    let mut last_check = None;
    let mut seen_request = String::new();
    let mut began = Instant::now();
    while host.process.running() {
        host.config = Config::load(&root)?;
        if !host.config.enabled {
            log(&root, "Updater disabled; exiting without changing server.");
            return Ok(());
        }
        let process_created = windows::created(host.process.handle)?;
        let status = json!({"pid":host.process.pid,"serverCreated":process_created,"updaterPid":std::process::id(),"updaterVersion":env!("CARGO_PKG_VERSION"),"guardianVersion":current,"status":"monitoring","downloadAutomatically":host.config.download,"restartAutomatically":host.config.restart});
        if last_status.as_ref() != Some(&status) {
            atomic_json(&dir.join("status.json"), &status)?;
            last_status = Some(status);
        }
        let mut action = None;
        if let Some(r) = read_json(&dir.join("request.json")) {
            if r["pid"] == host.process.pid && r["serverCreated"] == process_created {
                if let Some(id) = r["id"].as_str() {
                    if id != seen_request {
                        seen_request = id.into();
                        action = r["action"].as_str().map(str::to_owned);
                    }
                }
            }
        }
        let due = (host.config.download || host.config.restart)
            && last_check.is_none_or(|t: Instant| {
                t.elapsed() >= Duration::from_secs(host.config.interval_minutes * 60)
            });
        let manual = action
            .as_deref()
            .is_some_and(|a| matches!(a, "update" | "apply"));
        let need_fetch = due
            || action
                .as_deref()
                .is_some_and(|a| matches!(a, "check" | "update"));
        let mut fetch_ok = true;
        if need_fetch {
            last_check = Some(Instant::now());
            let fetch = action.as_deref() != Some("check")
                && (host.config.download || action.as_deref() == Some("update"));
            if let Err(e) = download(&host, &current, fetch) {
                fetch_ok = false;
                log(&root, &format!("Update check/staging failed: {e}"));
            }
        }
        let startup_ready = startup_pending
            && read_json(&dir.join("health.json")).is_some_and(|v| {
                startup_health_matches(&v, host.process.pid, process_created, &current)
            });
        if startup_ready {
            startup_pending = false;
            log(&root, "Startup complete; applying any staged newer release without the minimum uptime delay.");
        }
        let automatic = host.config.restart
            && (startup_ready
                || began.elapsed() >= Duration::from_secs(host.config.minimum_uptime_seconds))
            && last_apply.is_none_or(|t: Instant| {
                t.elapsed() >= Duration::from_secs(host.config.interval_minutes * 60)
            });
        if ((manual && fetch_ok) || (!manual && automatic)) && dir.join("ready.json").is_file() {
            last_apply = Some(Instant::now());
            let previous_pid = host.process.pid;
            if let Err(e) = perform(
                &mut host,
                &dll,
                &mut current,
                manual,
                startup_ready && !manual,
            ) {
                log(&root, &format!("Update not applied/confirmed: {e}"));
                // A retained transaction means no further attempts until the next process start.
                if dir.join("transaction.json").exists() {
                    while host.process.running() {
                        std::thread::sleep(Duration::from_secs(1));
                    }
                    return Ok(());
                }
            }
            if previous_pid != host.process.pid {
                began = Instant::now();
            } else if automatic {
                began = Instant::now();
            }
        }
        std::thread::sleep(Duration::from_secs(1));
    }
    log(
        &root,
        "Server process exited normally; updater exiting without restarting it.",
    );
    let _ = atomic_json(
        &dir.join("status.json"),
        &json!({"pid":host.process.pid,"updaterPid":std::process::id(),"status":"stopped"}),
    );
    Ok(())
}
fn startup_health_matches(v: &Value, pid: u32, created: u64, version: &str) -> bool {
    v["pid"] == pid
        && v["serverCreated"] == created
        && v["version"] == version
        && v["status"] == "ready"
}
#[cfg(test)]
mod startup_tests {
    use super::*;
    #[test]
    fn companion_logs_reach_general_and_configured_server_log() {
        let root = std::env::temp_dir().join(nonce());
        fs::create_dir_all(root.join("custom-logs")).unwrap();
        fs::write(
            root.join("enshrouded_server.json"),
            br#"{"logDirectory":"./custom-logs"}"#,
        )
        .unwrap();
        fs::write(
            root.join("custom-logs/enshrouded_server.log"),
            b"existing\n",
        )
        .unwrap();
        log(&root, "startup update test");
        for path in [
            "guardian/updater.log",
            "guardian/guardian.log",
            "custom-logs/enshrouded_server.log",
        ] {
            assert!(fs::read_to_string(root.join(path))
                .unwrap()
                .contains("startup update test"));
        }
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn startup_requires_current_process_version_and_ready_hooks() {
        let good = json!({"pid":123,"serverCreated":456,"version":"3.2.2","status":"ready"});
        assert!(startup_health_matches(&good, 123, 456, "3.2.2"));
        assert!(!startup_health_matches(&good, 124, 456, "3.2.2"));
        assert!(!startup_health_matches(&good, 123, 457, "3.2.2"));
        assert!(!startup_health_matches(&good, 123, 456, "3.2.1"));
        let mut pending = good;
        pending["status"] = json!("starting");
        assert!(!startup_health_matches(&pending, 123, 456, "3.2.2"));
    }
}
fn main() {
    if let Err(e) = run() {
        let args: Vec<_> = std::env::args().collect();
        let root = args
            .iter()
            .position(|a| a == "--root")
            .and_then(|i| args.get(i + 1))
            .map(PathBuf::from)
            .or_else(|| {
                std::env::current_exe()
                    .ok()
                    .and_then(|p| p.parent().map(Path::to_path_buf))
            });
        if let Some(root) = root {
            log(&root, &format!("Updater stopped: {e}"));
        }
        std::process::exit(1);
    }
}
