//! Optional outbound publication to Guardian Cluster. All disk and network work runs off the game thread.
use crate::logging;
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet, HashSet},
    fs::{self, File},
    io::{Read, Seek, SeekFrom},
    net::IpAddr,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering::Relaxed},
        Mutex, OnceLock,
    },
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use windows_sys::Win32::Networking::WinHttp::*;

const INGEST: &str = include_str!(concat!(
    env!("OUT_DIR"),
    "/cluster-ingest-",
    env!("CARGO_PKG_VERSION"),
    ".txt"
));
const HOST: &str = "guardian.coddafy.com";
const REPORT_LIMIT: u64 = 2 * 1024 * 1024;
const BODY_LIMIT: usize = 8 * 1024 * 1024;
const SNAPSHOT_INTERVAL: Duration = Duration::from_secs(15);
static ENABLED: AtomicBool = AtomicBool::new(false);
static QUEUE_CHARACTERS: AtomicBool = AtomicBool::new(false);
static ONLINE: AtomicU64 = AtomicU64::new(0);
static CHARACTER_WORKER: OnceLock<std::thread::Thread> = OnceLock::new();
static NATIVE_PRESENCE: AtomicBool = AtomicBool::new(false);
static TRACKED_SESSIONS: OnceLock<Mutex<HashSet<u32>>> = OnceLock::new();

fn seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

pub fn sampling_enabled() -> bool {
    ENABLED.load(Relaxed)
}

pub fn sample_online(connections: [u32; 16]) {
    let count = connections.iter().filter(|handle| **handle != 0).count();
    ONLINE.store((seconds() << 8) | count as u64, Relaxed);
}

fn online() -> Option<u64> {
    if !NATIVE_PRESENCE.load(Relaxed) {
        return TRACKED_SESSIONS
            .get()?
            .lock()
            .ok()
            .map(|sessions| sessions.len() as u64);
    }
    let sample = ONLINE.load(Relaxed);
    (sample != 0 && seconds().abs_diff(sample >> 8) <= 10).then_some(sample & 255)
}

pub fn track_session(handle: u32, joined: bool) {
    if handle == 0 || NATIVE_PRESENCE.load(Relaxed) || !sampling_enabled() {
        return;
    }
    if let Ok(mut sessions) = TRACKED_SESSIONS
        .get_or_init(|| Mutex::new(HashSet::new()))
        .lock()
    {
        if joined {
            sessions.insert(handle);
        } else {
            sessions.remove(&handle);
        }
    }
}

pub(crate) fn read_json(path: &Path) -> Option<Value> {
    let mut data = Vec::new();
    File::open(path)
        .ok()?
        .take(REPORT_LIMIT + 1)
        .read_to_end(&mut data)
        .ok()?;
    if data.len() as u64 > REPORT_LIMIT {
        return None;
    }
    serde_json::from_slice(data.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&data)).ok()
}

fn address(value: &Value) -> Option<IpAddr> {
    value.as_str()?.parse().ok()
}

struct Config {
    addresses: Vec<IpAddr>,
    steam: Value,
}

impl Config {
    fn load(root: &Path) -> Result<Option<Self>, &'static str> {
        let path = root.join("guardian.json");
        let value = if path.exists() {
            read_json(&path)
                .filter(Value::is_object)
                .ok_or("could not read guardian.json")?
        } else {
            Value::Null
        };
        let config = &value["publication"];
        if !config.is_object() && !config.is_null() {
            return Err("publication must be an object");
        }
        match config.get("enabled") {
            None | Some(Value::Bool(true)) => {}
            Some(Value::Bool(false)) => return Ok(None),
            _ => return Err("publication.enabled must be a boolean"),
        }
        let addresses = match config.get("publicIps") {
            None => Vec::new(),
            Some(value) => value
                .as_array()
                .filter(|a| a.len() <= 32)
                .and_then(|list| list.iter().map(address).collect())
                .ok_or("invalid publication.publicIps")?,
        };
        let steam = &config["steamConnection"];
        let steam = if steam.is_null() {
            Value::Null
        } else {
            let ip = address(&steam["ip"]).ok_or("invalid publication.steamConnection.ip")?;
            let port = steam["port"]
                .as_u64()
                .filter(|p| (1..=65535).contains(p))
                .ok_or("invalid publication.steamConnection.port")?;
            json!({"ip":ip, "port":port})
        };
        Ok(Some(Self { addresses, steam }))
    }
}

fn steam_build(root: &Path) -> Option<String> {
    let path = root.parent()?.parent()?.join("appmanifest_2278520.acf");
    let text = fs::read_to_string(path).ok()?;
    text.lines().find_map(|line| {
        let build = line
            .trim_start()
            .strip_prefix("\"buildid\"")?
            .trim()
            .strip_prefix('"')?
            .strip_suffix('"')?;
        (!build.is_empty() && build.len() <= 32 && build.bytes().all(|b| b.is_ascii_digit()))
            .then(|| build.into())
    })
}

fn mods(root: &Path, started: &str) -> Vec<Value> {
    let mut loaded = BTreeSet::new();
    // Read the current boot's activation/deactivation events, never infer activation from DLL files.
    if let Ok(file) = File::open(root.join("shroudtopia.log")) {
        use std::io::{BufRead, BufReader};
        let mut boot_seen = false;
        for line in BufReader::new(file).lines().map_while(Result::ok) {
            let Some((stamp, rest)) = line.strip_prefix('[').and_then(|s| s.split_once(']')) else {
                continue;
            };
            if stamp < started {
                continue;
            }
            let Some((_, event)) = rest.split_once("] ") else {
                continue;
            };
            if event == "Configuration loaded." {
                loaded.clear();
                boot_seen = true;
            }
            if !boot_seen {
                continue;
            }
            if let Some(name) = event
                .strip_prefix("Activating: ")
                .filter(|n| !n.trim().is_empty() && n.len() <= 200)
            {
                if loaded.len() < 299 {
                    loaded.insert(name.to_owned());
                }
            } else if let Some(name) = event.strip_prefix("Deactivating: ") {
                loaded.remove(name);
            }
        }
    }
    loaded.remove("Guardian");
    let mut result = vec![json!({"name":"Guardian", "version":env!("CARGO_PKG_VERSION")})];
    result.extend(
        loaded
            .into_iter()
            .map(|name| json!({"name":name, "version":null})),
    );
    result
}

fn accounts(root: &Path) -> std::io::Result<BTreeMap<String, PathBuf>> {
    Ok(fs::read_dir(root)?
        .flatten()
        .filter_map(|entry| {
            let id = entry.file_name().into_string().ok()?;
            (id.len() == 17
                && id.bytes().all(|b| b.is_ascii_digit())
                && entry.file_type().ok()?.is_dir())
            .then(|| (id, entry.path()))
        })
        .collect())
}

fn character(id: &str, path: &Path, acknowledged: Option<&String>) -> Option<(String, Vec<u8>)> {
    encode_character(id, read_json(&path.join("server_save.json"))?, acknowledged)
}

fn encode_character(
    id: &str,
    report: Value,
    acknowledged: Option<&String>,
) -> Option<(String, Vec<u8>)> {
    if report["steam_id_64"] != id {
        return None;
    }
    let updated_at = report["updatedAtUtc"].as_str()?;
    if updated_at.len() < 20
        || updated_at.len() > 24
        || !updated_at.ends_with('Z')
        || !updated_at
            .bytes()
            .all(|b| b.is_ascii_digit() || b"-T:.Z".contains(&b))
    {
        return None;
    }
    let updated_at = if updated_at.len() == 20 {
        format!("{}.000Z", updated_at.strip_suffix('Z')?)
    } else {
        updated_at.to_owned()
    };
    if acknowledged.is_some_and(|previous| previous >= &updated_at) {
        return None;
    }
    let name = ["steamname", "steam_account_name", "character_name"]
        .iter()
        .find_map(|field| {
            report[*field]
                .as_str()
                .filter(|name| !name.trim().is_empty())
        })
        .unwrap_or(id)
        .chars()
        .take(100)
        .collect::<String>();
    let body = serde_json::to_vec(
        &json!({"playerId":id, "name":name, "updatedAt":updated_at, "data":report}),
    )
    .ok()?;
    Some((updated_at, body))
}

fn metadata(
    root: &Path,
    config: &Config,
    server_id: &str,
    build: &str,
    started: &str,
    game: &Value,
    native_log: &Path,
) -> Value {
    let configuration = redact(game);
    let capacity = game["slotCount"].as_u64().filter(|n| *n <= i32::MAX as u64);
    let (loader, mut mods) = loader_details(root, started);
    let live_map = live_map_details(root, game, &mods);
    if live_map["active"] == true && mods.len() < 300 && !mods.iter().any(is_live_map_mod) {
        mods.push(json!({"name":"Live Map", "version":null}));
    }
    let revision = native_version(native_log);
    let executable_version = executable_resource_version();
    let name: String = game["name"]
        .as_str()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or(server_id)
        .chars()
        .take(100)
        .collect();
    json!({
        "kind":"server", "serverId":server_id, "name":name, "observedAt":logging::agora_millis(),
        "configuration":configuration, "builds":{"game":build, "gameRevision":revision,
            "executableVersion":executable_version, "guardian":env!("CARGO_PKG_VERSION"), "steam":steam_build(root)},
        "mods":mods, "modLoader":loader, "liveMap":live_map, "publicIps":config.addresses, "steamConnection":config.steam,
        "capacity":capacity, "availabilityPct":null
    })
}

fn redact(value: &Value) -> Value {
    match value {
        Value::Object(entries) => Value::Object(
            entries
                .iter()
                .filter_map(|(key, value)| {
                    let normalized: String = key
                        .to_ascii_lowercase()
                        .chars()
                        .filter(char::is_ascii_alphanumeric)
                        .collect();
                    let sensitive = [
                        "pass",
                        "token",
                        "secret",
                        "credential",
                        "apikey",
                        "privatekey",
                    ]
                    .iter()
                    .any(|word| normalized.contains(word));
                    (!sensitive).then(|| (key.clone(), redact(value)))
                })
                .collect(),
        ),
        Value::Array(entries) => Value::Array(entries.iter().map(redact).collect()),
        _ => value.clone(),
    }
}

pub(crate) fn log_tail(path: &Path) -> std::io::Result<String> {
    let mut file = File::open(path)?;
    let limit = 256 * 1024;
    let start = file.metadata()?.len().saturating_sub(limit);
    file.seek(SeekFrom::Start(start))?;
    let mut bytes = Vec::new();
    file.take(limit).read_to_end(&mut bytes)?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

fn native_version(path: &Path) -> Option<String> {
    let mut content = Vec::new();
    File::open(path)
        .ok()?
        .take(256 * 1024)
        .read_to_end(&mut content)
        .ok()?;
    let content = String::from_utf8_lossy(&content);
    let (_, version) = content.split_once("Game Version (SVN): ")?;
    Some(version.split_whitespace().next()?.to_owned())
}

fn executable_resource_version() -> Option<String> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::{
        GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW, VS_FIXEDFILEINFO,
    };
    let path: Vec<u16> = std::env::current_exe()
        .ok()?
        .as_os_str()
        .encode_wide()
        .chain([0])
        .collect();
    unsafe {
        let length = GetFileVersionInfoSizeW(path.as_ptr(), std::ptr::null_mut());
        if length == 0 || length > 1024 * 1024 {
            return None;
        }
        let mut bytes = vec![0u32; (length as usize).div_ceil(4)];
        if GetFileVersionInfoW(path.as_ptr(), 0, length, bytes.as_mut_ptr().cast()) == 0 {
            return None;
        }
        let mut result = std::ptr::null_mut();
        let mut size = 0;
        if VerQueryValueW(
            bytes.as_ptr().cast(),
            [92u16, 0].as_ptr(),
            &mut result,
            &mut size,
        ) == 0
            || result.is_null()
            || (size as usize) < std::mem::size_of::<VS_FIXEDFILEINFO>()
        {
            return None;
        }
        let info = result.cast::<VS_FIXEDFILEINFO>().read_unaligned();
        if info.dwSignature != 0xfeef04bd {
            return None;
        }
        Some(format!(
            "{}.{}.{}.{}",
            info.dwFileVersionMS >> 16,
            info.dwFileVersionMS & 0xffff,
            info.dwFileVersionLS >> 16,
            info.dwFileVersionLS & 0xffff
        ))
    }
}

fn kiln_mods(log: &str) -> BTreeMap<String, Option<String>> {
    let mut active = BTreeMap::new();
    let mut registered_versions = BTreeMap::new();
    let mut shroudtopia_active = BTreeSet::new();
    for line in log.lines() {
        if let Some((_, body)) = line.split_once("[kiln] plugin ") {
            if let Some((_, details)) = body.split_once(" loaded: ") {
                if let Some((name, version)) = details.rsplit_once(' ') {
                    active.insert(name.to_owned(), Some(version.to_owned()));
                }
            }
        }
        if let Some((_, registration)) = line.split_once("[shroudtopia] Registered mod: ") {
            // Kiln logs "Registered mod: <name> <version> by <author> (...)".
            if let Some((metadata, _)) = registration.split_once(" by ") {
                if let Some((name, version)) = metadata.rsplit_once(' ') {
                    if !name.trim().is_empty() && !version.is_empty() {
                        registered_versions.insert(name.to_owned(), version.to_owned());
                    }
                }
            }
        } else if let Some((_, name)) = line.split_once("[shroudtopia] Activating: ") {
            shroudtopia_active.insert(name.to_owned());
        } else if let Some((_, name)) = line.split_once("[shroudtopia] Deactivating: ") {
            shroudtopia_active.remove(name);
        }
    }
    for name in shroudtopia_active {
        let version = registered_versions.remove(&name);
        if version.is_some() {
            active.insert(name, version);
        } else {
            active.entry(name).or_insert(None);
        }
    }
    active
}

fn loader_details(root: &Path, started: &str) -> (Value, Vec<Value>) {
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    let loaded = |name: &str| {
        let name: Vec<_> = name.encode_utf16().chain([0]).collect();
        unsafe { !GetModuleHandleW(name.as_ptr()).is_null() }
    };
    if loaded("kiln-core.dll") {
        let mut active = vec![json!({"name":"Guardian", "version":env!("CARGO_PKG_VERSION")})];
        let proxy = log_tail(&root.join("kiln/logs/proxy.log")).unwrap_or_default();
        let version = proxy
            .lines()
            .rev()
            .find_map(|line| line.strip_prefix("Kiln proxy ")?.split_whitespace().next());
        if let Ok(log) = log_tail(&root.join("kiln/logs/kiln.log")) {
            let mut seen: HashSet<String> = active
                .iter()
                .filter_map(|item| item["name"].as_str().map(str::to_owned))
                .collect();
            for (name, version) in kiln_mods(&log) {
                if active.len() == 300 {
                    break;
                }
                if !name.trim().is_empty() && name.len() <= 200 && seen.insert(name.clone()) {
                    active.push(json!({"name":name,"version":version}));
                }
            }
        }
        (json!({"name":"Kiln","version":version}), active)
    } else {
        (
            json!({"name":"Shroudtopia","version":null}),
            mods(root, started),
        )
    }
}

fn server_started_at() -> Option<SystemTime> {
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};
    unsafe {
        let mut created = std::mem::zeroed();
        let mut exit = std::mem::zeroed();
        let mut kernel = std::mem::zeroed();
        let mut user = std::mem::zeroed();
        let ok = GetProcessTimes(
            GetCurrentProcess(),
            &mut created,
            &mut exit,
            &mut kernel,
            &mut user,
        );
        let ticks = (u64::from(created.dwHighDateTime) << 32) | u64::from(created.dwLowDateTime);
        (ok != 0).then_some(
            UNIX_EPOCH + Duration::from_nanos(ticks.saturating_sub(116444736000000000) * 100),
        )
    }
}

fn wait_for_startup(log: &Path) {
    let launched = server_started_at();
    loop {
        if fs::metadata(log)
            .and_then(|m| m.modified())
            .is_ok_and(|modified| launched.is_none_or(|start| modified >= start))
            && log_tail(log)
                .is_ok_and(|text| text.contains("Switching state from LoadEcsScene to Run"))
        {
            return;
        }
        std::thread::sleep(Duration::from_secs(1));
    }
}

fn public_map_url(value: &str) -> Option<String> {
    let value = value.trim();
    if value.is_empty()
        || value.len() > 2048
        || value.contains('\\')
        || value.chars().any(char::is_control)
    {
        return None;
    }
    let address = if value.contains("://") {
        value.to_owned()
    } else {
        format!("http://{value}")
    };
    let mut url = url::Url::parse(&address).ok()?;
    if !matches!(url.scheme(), "http" | "https")
        || url.host().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return None;
    }
    url.set_query(None);
    url.set_fragment(None);
    Some(url.into())
}

fn live_map_setting(root: &Path, key: &str) -> String {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::System::WindowsProgramming::GetPrivateProfileStringW;
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<_>>();
    let path: Vec<u16> = root
        .join("livemap.ini")
        .as_os_str()
        .encode_wide()
        .chain([0])
        .collect();
    let mut output = [0u16; 2049];
    let length = unsafe {
        GetPrivateProfileStringW(
            wide("livemap").as_ptr(),
            wide(key).as_ptr(),
            std::ptr::null(),
            output.as_mut_ptr(),
            output.len() as u32,
            path.as_ptr(),
        )
    };
    if length as usize >= output.len() - 1 {
        return String::new();
    }
    String::from_utf16_lossy(&output[..length as usize])
}

fn live_map_runtime(log: &str) -> (Option<bool>, Option<u16>, Option<String>) {
    let mut active = None;
    let mut port = None;
    let mut url = None;
    for line in log.lines() {
        if line.contains(" livemap ") && line.contains(" starting") {
            if let Some((_, settings)) = line.split_once("Enabled=") {
                active = settings
                    .split_whitespace()
                    .next()
                    .and_then(|value| match value {
                        "0" => Some(false),
                        "1" => Some(true),
                        _ => None,
                    });
                port = settings
                    .split_once("Port=")
                    .and_then(|(_, value)| value.split_whitespace().next())
                    .and_then(|value| value.parse::<u16>().ok())
                    .filter(|port| *port != 0);
                url = None;
            }
        } else if active == Some(true) {
            if let Some((_, address)) = line.split_once(" map link: ") {
                if address.starts_with("http://") || address.starts_with("https://") {
                    if let Some(address) = public_map_url(address) {
                        url = Some(address);
                    }
                }
            }
        }
    }
    (active, port, url)
}

fn is_live_map_mod(entry: &Value) -> bool {
    let name = entry["name"]
        .as_str()
        .unwrap_or_default()
        .to_ascii_lowercase();
    matches!(
        name.trim().replace([' ', '-', '_'], "").as_str(),
        "livemap" | "enshroudedlivemap" | "livemap.dll"
    )
}

fn live_map_details(root: &Path, game: &Value, mods: &[Value]) -> Value {
    let log = root.join("livemap.log");
    let current_log = fs::metadata(&log)
        .and_then(|file| file.modified())
        .ok()
        .zip(server_started_at())
        .is_some_and(|(modified, started)| modified >= started);
    let runtime = if current_log {
        log_tail(&log).ok()
    } else {
        None
    };
    let (enabled, listening_port, published) =
        live_map_runtime(runtime.as_deref().unwrap_or_default());
    let active = enabled.unwrap_or_else(|| mods.iter().any(is_live_map_mod))
        && live_map_setting(root, "Enabled").trim() != "0";
    if !active {
        return json!({"active":false,"url":null,"port":null});
    }
    let configured_port = live_map_setting(root, "Port");
    let port = listening_port.unwrap_or_else(|| {
        let port = configured_port.trim();
        if port.is_empty() || port.eq_ignore_ascii_case("auto") || port == "0" {
            game["queryPort"]
                .as_u64()
                .and_then(|v| u16::try_from(v).ok())
                .filter(|v| *v != 0)
                .unwrap_or(15680)
        } else {
            port.parse::<u16>()
                .ok()
                .filter(|v| *v != 0)
                .unwrap_or(15680)
        }
    });
    let url = published.or_else(|| public_map_url(&live_map_setting(root, "PublicUrl")));
    json!({"active":true,"url":url,"port":port})
}

fn ping_average(log: &Path) -> Option<u64> {
    if fs::metadata(log).ok()?.modified().ok()?.elapsed().ok()? > Duration::from_secs(45) {
        return None;
    }
    let text = log_tail(log).ok()?;
    average_session_ping(&text)
}

fn elapsed_log_seconds(line: &str) -> Option<u64> {
    let timestamp = line.split_once(' ')?.1.split_once(',')?.0;
    let (hours, rest) = timestamp.split_once(':')?;
    let (minutes, seconds) = rest.split_once(':')?;
    Some(
        hours.parse::<u64>().ok()? * 3600
            + minutes.parse::<u64>().ok()? * 60
            + seconds.parse::<u64>().ok()?,
    )
}

fn average_session_ping(log: &str) -> Option<u64> {
    let latest = log.lines().rev().find_map(elapsed_log_seconds)?;
    let mut sample = None;
    let mut machines = BTreeMap::new();
    let mut start = None;
    for line in log.lines() {
        if line.contains("-------------- Session ----------------") {
            start = elapsed_log_seconds(line);
            machines.clear();
        } else if let Some(timestamp) = start {
            if line.ends_with("---------------------------------------") {
                sample = Some((timestamp, std::mem::take(&mut machines)));
                start = None;
                continue;
            }
            let Some((_, machine)) = line.split_once("m#") else {
                continue;
            };
            let Some((slot, rest)) = machine.split_once('(') else {
                continue;
            };
            if slot.parse::<u32>().is_ok_and(|slot| slot != 0) {
                if let Some(ping) = rest
                    .split_once(", ping ")
                    .and_then(|(_, s)| s.split_once(" ms").map(|(v, _)| v))
                    .and_then(|value| value.parse::<u32>().ok())
                    .filter(|ping| *ping != 0)
                {
                    machines.insert(slot, u64::from(ping));
                }
            }
        }
    }
    let (timestamp, machines) = sample?;
    let count = machines.len() as u64;
    if count == 0 || latest.saturating_sub(timestamp) > 45 {
        return None;
    }
    Some((machines.values().sum::<u64>() + count / 2) / count)
}

struct Handle(*mut std::ffi::c_void);
impl Drop for Handle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                WinHttpCloseHandle(self.0);
            }
        }
    }
}

fn post(
    path: &str,
    body: &[u8],
    key: Option<&str>,
    expected_status: u32,
) -> Result<Vec<u8>, String> {
    use std::ptr::{null, null_mut};
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<_>>();
    let network_error = || {
        format!(
            "HTTPS request failed ({})",
            std::io::Error::last_os_error().raw_os_error().unwrap_or(0)
        )
    };
    unsafe {
        let session = Handle(WinHttpOpen(
            wide("Guardian-Cluster").as_ptr(),
            WINHTTP_ACCESS_TYPE_DEFAULT_PROXY,
            null(),
            null(),
            0,
        ));
        if session.0.is_null() || WinHttpSetTimeouts(session.0, 5000, 5000, 10000, 10000) == 0 {
            return Err(network_error());
        }
        let connection = Handle(WinHttpConnect(session.0, wide(HOST).as_ptr(), 443, 0));
        if connection.0.is_null() {
            return Err(network_error());
        }
        let request = Handle(WinHttpOpenRequest(
            connection.0,
            wide("POST").as_ptr(),
            wide(path).as_ptr(),
            null(),
            null(),
            null(),
            WINHTTP_FLAG_SECURE,
        ));
        if request.0.is_null() {
            return Err(network_error());
        }
        let policy = WINHTTP_OPTION_REDIRECT_POLICY_NEVER;
        if WinHttpSetOption(
            request.0,
            WINHTTP_OPTION_REDIRECT_POLICY,
            (&policy as *const u32).cast(),
            4,
        ) == 0
        {
            return Err(network_error());
        }
        let mut headers =
            format!("Content-Type: application/json\r\nAuthorization: Bearer {INGEST}\r\n");
        if let Some(key) = key {
            headers.push_str(&format!("Idempotency-Key: {key}\r\n"));
        }
        let headers = wide(&headers);
        let size = body.len() as u32;
        if WinHttpSendRequest(
            request.0,
            headers.as_ptr(),
            u32::MAX,
            if body.is_empty() {
                null()
            } else {
                body.as_ptr().cast()
            },
            size,
            size,
            0,
        ) == 0
            || WinHttpReceiveResponse(request.0, null_mut()) == 0
        {
            return Err(network_error());
        }
        let mut status = 0u32;
        let mut size = 4;
        if WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            null(),
            (&mut status as *mut u32).cast(),
            &mut size,
            null_mut(),
        ) == 0
        {
            return Err(network_error());
        }
        if status != expected_status {
            return Err(format!("HTTP {status}"));
        }
        let mut response = Vec::new();
        if status == 200 {
            let mut block = [0u8; 256];
            loop {
                let mut read = 0;
                if WinHttpReadData(
                    request.0,
                    block.as_mut_ptr().cast(),
                    block.len() as u32,
                    &mut read,
                ) == 0
                {
                    return Err(network_error());
                }
                if read == 0 {
                    break;
                }
                if response.len() + read as usize > 1024 {
                    return Err("oversized cluster response".into());
                }
                response.extend_from_slice(&block[..read as usize]);
            }
        }
        Ok(response)
    }
}

fn uuid_v4(id: &str) -> bool {
    id.len() == 36
        && id.as_bytes()[14] == b'4'
        && b"89ab".contains(&id.as_bytes()[19])
        && id.bytes().enumerate().all(|(index, byte)| {
            if matches!(index, 8 | 13 | 18 | 23) {
                byte == b'-'
            } else {
                byte.is_ascii_hexdigit()
            }
        })
}

fn new_request_key() -> std::io::Result<String> {
    use windows_sys::Win32::Security::Cryptography::{
        BCryptGenRandom, BCRYPT_USE_SYSTEM_PREFERRED_RNG,
    };
    let mut bytes = [0u8; 16];
    let status = unsafe {
        BCryptGenRandom(
            std::ptr::null_mut(),
            bytes.as_mut_ptr(),
            16,
            BCRYPT_USE_SYSTEM_PREFERRED_RNG,
        )
    };
    if status != 0 {
        return Err(std::io::Error::other(
            "could not generate the cluster request ID",
        ));
    }
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    let mut key = String::with_capacity(36);
    for (index, byte) in bytes.iter().enumerate() {
        use std::fmt::Write;
        if matches!(index, 4 | 6 | 8 | 10) {
            key.push('-');
        }
        write!(&mut key, "{byte:02x}").expect("format UUID");
    }
    Ok(key)
}

fn retry<T>(description: &str, mut send: impl FnMut() -> Result<T, String>) -> T {
    let mut delay = 5;
    loop {
        match send() {
            Ok(result) => return result,
            Err(error) => {
                let approval = if error == "HTTP 403" {
                    " Check ingest approval in the cluster panel."
                } else {
                    ""
                };
                logging::log_arquivo(&format!(
                    "Cluster {description} failed ({error}); retry in {delay}s.{approval}"
                ));
                std::thread::sleep(Duration::from_secs(delay));
                delay = (delay * 2).min(300);
            }
        }
    }
}

fn save_server_id(root: &Path, id: &str) -> std::io::Result<()> {
    let path = root.join("guardian.json");
    let mut config = match fs::read(&path) {
        Ok(bytes) => {
            serde_json::from_slice::<Value>(bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&bytes))?
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => json!({}),
        Err(error) => return Err(error),
    };
    let object = config.as_object_mut().ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "guardian.json must be an object",
        )
    })?;
    if object.get("serverId").and_then(Value::as_str) == Some(id) {
        return Ok(());
    }
    object.insert("serverId".into(), json!(id));
    crate::updater_common::atomic_json(&path, &config).map_err(std::io::Error::other)
}

fn resolve_server_id(
    root: &Path,
    data: &Path,
    request: impl FnOnce(&str) -> Result<String, String>,
) -> std::io::Result<String> {
    let path = data.join("publication-identity.json");
    let mut identity = match fs::read(&path) {
        Ok(bytes) => serde_json::from_slice::<Value>(&bytes)?,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            let identity = json!({"requestKey":new_request_key()?});
            logging::gravar_atomico(&path, &serde_json::to_vec_pretty(&identity)?)?;
            identity
        }
        Err(error) => return Err(error),
    };
    let key = identity["requestKey"]
        .as_str()
        .filter(|key| uuid_v4(key))
        .ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "invalid cluster request key",
            )
        })?;
    let id = request(key).map_err(std::io::Error::other)?;
    if !uuid_v4(&id) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "cluster returned an invalid server ID",
        ));
    }
    identity["serverId"] = json!(id);
    logging::gravar_atomico(&path, &serde_json::to_vec_pretty(&identity)?)?;
    save_server_id(root, &id)?;
    logging::log_arquivo("Cluster server ID issued and saved in guardian.json.");
    Ok(id)
}

fn publish(root: &Path, build: &str, started: &str, config: Config) -> std::io::Result<()> {
    let data = root.join("guardian");
    let game = read_json(&root.join("enshrouded_server.json"))
        .filter(Value::is_object)
        .unwrap_or_else(|| json!({}));
    let native_log = root
        .join(game["logDirectory"].as_str().unwrap_or("./logs"))
        .join("enshrouded_server.log");
    wait_for_startup(&native_log);
    let server_id = resolve_server_id(root, &data, |key| {
        let response = post("/api/ingest/server-id", &[], Some(key), 200)?;
        let response: Value =
            serde_json::from_slice(&response).map_err(|_| "invalid server ID response")?;
        response["serverId"]
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| "missing server ID in the response".into())
    })
    .map_err(|error| {
        let approval = if error.to_string() == "HTTP 403" {
            " Approve the ingest in the Cluster panel and restart the server."
        } else {
            " The ID will be requested again on the next server startup."
        };
        std::io::Error::other(format!(
            "server ID could not be confirmed ({error}).{approval}"
        ))
    })?;
    if Config::load(root).map_err(std::io::Error::other)?.is_none() {
        QUEUE_CHARACTERS.store(false, Relaxed);
        return Ok(());
    }
    let server = metadata(
        root,
        &config,
        &server_id,
        build,
        started,
        &game,
        &native_log,
    );
    retry("startup metadata", || send(&server));
    logging::log_arquivo("Cluster startup metadata accepted.");
    let presence_data = data.clone();
    let presence_id = server_id.clone();
    std::thread::Builder::new()
        .name("guardian-cluster-presence".into())
        .spawn(move || publish_presence(&presence_data, &presence_id, &native_log))?;
    std::thread::Builder::new()
        .name("guardian-cluster-characters".into())
        .spawn(move || publish_characters(&data, &server_id))?;
    Ok(())
}

fn send(body: &Value) -> Result<(), String> {
    let bytes = serde_json::to_vec(body).map_err(|_| "could not serialize publication")?;
    if bytes.len() > BODY_LIMIT {
        return Err("publication exceeds request size".into());
    }
    post("/api/ingest", &bytes, None, 204).map(|_| ())
}

fn publish_presence(data: &Path, server_id: &str, native_log: &Path) {
    loop {
        let tick = Instant::now();
        let count = online().unwrap_or(0);
        let total = accounts(data)
            .ok()
            .map(|entries| entries.len().min(i32::MAX as usize));
        let body = json!({
            "kind":"presence", "serverId":server_id, "observedAt":logging::agora_millis(),
            "onlinePlayers":count, "totalPlayers":total,
            "pingMs": if count == 0 { None } else { ping_average(native_log) }
        });
        if let Err(error) = send(&body) {
            logging::log_arquivo(&format!(
                "Cluster presence failed ({error}); retry on next sample."
            ));
        }
        std::thread::sleep(SNAPSHOT_INTERVAL.saturating_sub(tick.elapsed()));
    }
}

/// Called by the existing save worker after the server report is persisted.
pub fn queue_character(data: &Path, sid: u64, report: &Value) {
    if !QUEUE_CHARACTERS.load(Relaxed) {
        return;
    }
    let directory = data.join("publication-outbox");
    let result = (|| -> std::io::Result<()> {
        let (_, bytes) = encode_character(&sid.to_string(), report.clone(), None)
            .ok_or_else(|| std::io::Error::other("invalid report"))?;
        if bytes.len() as u64 > REPORT_LIMIT {
            return Err(std::io::Error::other(
                "report exceeds the publication size limit",
            ));
        }
        fs::create_dir_all(&directory)?;
        let file = directory.join(format!("{}.json", crate::updater_common::nonce()));
        logging::gravar_atomico(&file, &bytes)
    })();
    if let Err(error) = result {
        logging::log_arquivo(&format!(
            "Could not queue a Cluster character report: {error}"
        ));
    }
    if let Some(worker) = CHARACTER_WORKER.get() {
        worker.unpark();
    }
}

fn deliver_character(server_id: &str, report: Value) -> Result<(), String> {
    send(&json!({
        "kind":"characters", "serverId":server_id, "observedAt":logging::agora_millis(), "characters":[report]
    }))
}

fn publish_characters(data: &Path, server_id: &str) {
    let _ = CHARACTER_WORKER.set(std::thread::current());
    let cursor = data.join("publication-state.json");
    let state = read_json(&cursor).unwrap_or_default();
    let mut acknowledged: BTreeMap<String, String> =
        if state["serverId"] == server_id && state["format"] == "json" {
            serde_json::from_value(state["acknowledged"].clone()).unwrap_or_default()
        } else {
            BTreeMap::new()
        };
    let outbox = data.join("publication-outbox");
    let mut backfill = true;
    loop {
        let result = (|| -> Result<(), String> {
            let mut queued: Vec<_> = match fs::read_dir(&outbox) {
                Ok(entries) => entries
                    .flatten()
                    .map(|entry| entry.path())
                    .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
                    .collect(),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => Vec::new(),
                Err(error) => return Err(error.to_string()),
            };
            queued.sort_unstable();
            for path in queued {
                let Some(report) = read_json(&path) else {
                    return Err("invalid report in the local publication outbox".into());
                };
                let id = report["playerId"]
                    .as_str()
                    .ok_or("missing queued player ID")?
                    .to_owned();
                let stamp = report["updatedAt"]
                    .as_str()
                    .ok_or("missing queued report date")?
                    .to_owned();
                deliver_character(server_id, report)?;
                let previous = acknowledged.entry(id).or_default();
                if *previous < stamp {
                    *previous = stamp;
                }
                save_cursor(&cursor, server_id, &acknowledged)?;
                fs::remove_file(path).map_err(|error| error.to_string())?;
            }
            if backfill {
                for (id, directory) in accounts(data).map_err(|error| error.to_string())? {
                    let Some((stamp, bytes)) = character(&id, &directory, acknowledged.get(&id))
                    else {
                        continue;
                    };
                    let report =
                        serde_json::from_slice(&bytes).map_err(|error| error.to_string())?;
                    deliver_character(server_id, report)?;
                    acknowledged.insert(id, stamp);
                    save_cursor(&cursor, server_id, &acknowledged)?;
                }
                backfill = false;
            }
            Ok(())
        })();
        if let Err(error) = result {
            logging::log_arquivo(&format!(
                "Cluster character delivery failed ({error}); reports retained."
            ));
            std::thread::sleep(Duration::from_secs(5));
        } else {
            std::thread::park_timeout(Duration::from_secs(15));
        }
    }
}

fn save_cursor(
    path: &Path,
    server_id: &str,
    acknowledged: &BTreeMap<String, String>,
) -> Result<(), String> {
    crate::updater_common::atomic_json(
        path,
        &json!({
            "serverId":server_id, "format":"json", "acknowledged":acknowledged
        }),
    )
}

pub fn start(build: String, native_presence: bool) {
    let root = logging::raiz();
    let started = logging::agora();
    // Loader activation of other mods may precede Guardian by one tick.
    let started = started.get(..10).unwrap_or(&started).to_owned();
    std::thread::spawn(move || match Config::load(&root) {
        Ok(Some(config)) => {
            NATIVE_PRESENCE.store(native_presence, Relaxed);
            ENABLED.store(true, Relaxed);
            QUEUE_CHARACTERS.store(true, Relaxed);
            logging::log("Cluster publication: ENABLED.");
            if let Err(error) = publish(&root, &build, &started, config) {
                ENABLED.store(false, Relaxed);
                logging::log_servidor(&format!("Cluster publication stopped: {error}"));
            }
        }
        Ok(None) => logging::log_arquivo("Cluster publication: DISABLED."),
        Err(error) => logging::log(&format!("Cluster publication disabled: {error}.")),
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn live_map_uses_runtime_link_or_configuration_without_publishing_credentials() {
        let old_and_current = concat!(
            "2026-12-01 18:03:51.000 livemap 1.13.4 starting via Shroudtopia: Enabled=1 Port=15680\n",
            "2026-12-01 18:03:52.000 map link: https://old.example/?key=stale\n",
            "2026-12-02 18:03:51.000 livemap 1.13.4 starting via Shroudtopia: Enabled=1 Port=15637\n",
        );
        assert_eq!(
            live_map_runtime(old_and_current),
            (Some(true), Some(15637), None)
        );
        let current = format!("{old_and_current}2026-12-02 18:03:52.000 map link: https://maps.example/map/?key=secret#part\n");
        assert_eq!(
            live_map_runtime(&current).2.as_deref(),
            Some("https://maps.example/map/")
        );
        assert!(public_map_url("https://username:secret@maps.example/").is_none());

        let root = std::env::temp_dir().join(crate::updater_common::nonce());
        fs::create_dir_all(&root).unwrap();
        let ini = root.join("livemap.ini");
        let mods = [json!({"name":"Livemap"})];
        let game = json!({"queryPort":15637});
        fs::write(&ini, "[livemap]\r\nEnabled=1\r\nPort=auto\r\nPublicUrl=https://configured.example/?key=private\r\n").unwrap();
        assert_eq!(
            live_map_details(&root, &game, &mods),
            json!({"active":true,"url":"https://configured.example/","port":15637})
        );
        fs::write(&ini, "[livemap]\r\nEnabled=0\r\n").unwrap();
        assert_eq!(
            live_map_details(&root, &game, &mods),
            json!({"active":false,"url":null,"port":null})
        );
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn kiln_reports_versions_only_for_activated_shroudtopia_mods() {
        let log = concat!(
            "[I 15:03:51.011] [kiln] plugin kiln-shroudtopia.dll loaded: kiln-shroudtopia 1.0.0\n",
            "[I 15:03:51.017] [plugin:kiln-shroudtopia.dll] [shroudtopia] Registered mod: Livemap 1.13.4 by oggii/edtereza (folder, mods/livemap.dll)\n",
            "[I 15:03:51.018] [plugin:kiln-shroudtopia.dll] [shroudtopia] Registered mod: Flight Mod 2.1.0 by Author (folder, mods/flight.dll)\n",
            "[I 15:03:51.558] [plugin:kiln-shroudtopia.dll] [shroudtopia] Activating: Livemap\n",
            "[I 15:03:51.560] [plugin:kiln-shroudtopia.dll] [shroudtopia] Activating: Flight Mod\n",
            "[I 15:03:51.562] [plugin:kiln-shroudtopia.dll] [shroudtopia] Deactivating: Flight Mod\n",
            "[I 15:03:51.564] [plugin:kiln-shroudtopia.dll] [shroudtopia] Activating: Unknown Mod\n",
        );
        let active = kiln_mods(log);
        assert_eq!(active["Livemap"].as_deref(), Some("1.13.4"));
        assert_eq!(active["kiln-shroudtopia"].as_deref(), Some("1.0.0"));
        assert_eq!(active["Unknown Mod"], None);
        assert!(!active.contains_key("Flight Mod"));
    }
    #[test]
    fn averages_only_recent_remote_ping_samples() {
        let log = concat!(
            "[I 00:00:02,000] -------------- Session ----------------\n",
            "[I 00:00:02,001]   m#0(128): up 0, ping 119 ms, OperatingNormally\n",
            "[I 00:00:02,001]   m#1(129): up 1, ping 15 ms, OperatingNormally\n",
            "[I 00:00:02,002]   m#2(130): up 2, ping 20 ms, OperatingNormally\n",
            "[I 00:00:02,003] ---------------------------------------\n",
        );
        assert_eq!(average_session_ping(log), Some(18));
        assert_eq!(
            average_session_ping(&format!("{log}[I 00:00:49,000] Other event\n")),
            None
        );
    }

    #[test]
    fn publication_is_enabled_by_default_and_sends_json_with_string_identity() {
        let root = std::env::temp_dir().join(crate::updater_common::nonce());
        fs::create_dir_all(&root).unwrap();
        assert!(Config::load(&root).unwrap().is_some());
        fs::write(
            root.join("guardian.json"),
            r#"{"publication":{"enabled":false}}"#,
        )
        .unwrap();
        assert!(Config::load(&root).unwrap().is_none());
        fs::write(root.join("guardian.json"), r#"{"publication":{}}"#).unwrap();
        let config = Config::load(&root).unwrap().unwrap();
        fs::write(
            root.join("enshrouded_server.json"),
            r#"{"name":"Test server","slotCount":16,"password":"do-not-export"}"#,
        )
        .unwrap();
        let game = read_json(&root.join("enshrouded_server.json")).unwrap();
        let body = metadata(
            &root,
            &config,
            "test-server",
            "6b0e847b",
            "2026-12-01",
            &game,
            &root.join("logs/enshrouded_server.log"),
        );
        assert_eq!(body["capacity"], 16);
        assert!(body.get("onlinePlayers").is_none());
        assert_eq!(
            body["configuration"],
            json!({"name":"Test server","slotCount":16})
        );
        assert!(!body.to_string().contains(INGEST));

        let id = "76561199244298543";
        let report = json!({"steamid":id,"steam_id_64":id,"steamname":"Steam Player","updatedAtUtc":"2026-12-01T00:00:00Z","character":{"level":1}});
        fs::write(root.join("server_save.json"), report.to_string()).unwrap();
        let (date, data) = character(id, &root, None).unwrap();
        let data: Value = serde_json::from_slice(&data).unwrap();
        assert_eq!(data["playerId"], id);
        assert_eq!(data["name"], "Steam Player");
        assert_eq!(data["data"], report);
        assert!(data.get("html").is_none());
        assert!(character(id, &root, Some(&date)).is_none());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn issued_identity_is_reused_and_keys_match_cluster_uuid_contract() {
        let root = std::env::temp_dir().join(crate::updater_common::nonce());
        fs::create_dir_all(&root).unwrap();
        let request_key = new_request_key().unwrap();
        let server_id = new_request_key().unwrap();
        assert!(uuid_v4(&request_key));
        assert!(uuid_v4(&server_id));
        assert!(!uuid_v4("manual-server-id"));
        let identity = json!({"requestKey":request_key,"serverId":server_id});
        fs::write(root.join("publication-identity.json"), identity.to_string()).unwrap();
        let config_path = root.join("guardian.json");
        let existing =
            json!({"mode":"observe","publication":{"enabled":true,"intervalSeconds":45}});
        fs::write(&config_path, existing.to_string()).unwrap();
        assert_eq!(
            resolve_server_id(&root, &root, |key| {
                assert_eq!(key, request_key);
                Ok(server_id.clone())
            })
            .unwrap(),
            server_id
        );
        let saved = read_json(&config_path).unwrap();
        assert_eq!(saved["serverId"], server_id);
        assert_eq!(saved["mode"], existing["mode"]);
        assert_eq!(saved["publication"], existing["publication"]);
        assert!(resolve_server_id(&root, &root, |key| {
            assert_eq!(key, request_key);
            Err("HTTP 403".into())
        })
        .is_err());
        assert!(resolve_server_id(&root, &root, |_| Ok("invalid-id".into())).is_err());
        assert_eq!(read_json(&config_path).unwrap(), saved);
        fs::remove_dir_all(root).unwrap();
    }
}
