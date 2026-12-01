//! Windows process API; the same companion can run inside the server's Wine prefix.
use std::{
    ffi::OsStr,
    os::windows::ffi::OsStrExt,
    path::Path,
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::*,
    Security::Cryptography::*,
    System::{Console::*, JobObjects::*, Threading::*},
};
pub struct Process {
    pub handle: HANDLE,
    pub pid: u32,
}
impl Drop for Process {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.handle);
        }
    }
}
fn error(s: &str) -> String {
    format!("{s}: {}", std::io::Error::last_os_error())
}
pub fn created(handle: HANDLE) -> Result<u64, String> {
    unsafe {
        let mut a: FILETIME = std::mem::zeroed();
        let mut b = a;
        let mut c = a;
        let mut d = a;
        if GetProcessTimes(handle, &mut a, &mut b, &mut c, &mut d) == 0 {
            return Err(error("GetProcessTimes"));
        }
        Ok((u64::from(a.dwHighDateTime) << 32) | u64::from(a.dwLowDateTime))
    }
}
impl Process {
    pub fn open(pid: u32, expected: &Path, creation: u64) -> Result<Self, String> {
        unsafe {
            if pid == 0 || pid == std::process::id() {
                return Err("Refusing invalid/self server PID".into());
            }
            let handle = OpenProcess(
                PROCESS_SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION,
                0,
                pid,
            );
            if handle.is_null() {
                return Err(error("OpenProcess"));
            }
            let p = Self { handle, pid };
            let mut path = vec![0u16; 32768];
            let mut len = path.len() as u32;
            if QueryFullProcessImageNameW(handle, 0, path.as_mut_ptr(), &mut len) == 0 {
                return Err(error("QueryFullProcessImageName"));
            }
            use std::os::windows::ffi::OsStringExt;
            let actual =
                std::path::PathBuf::from(std::ffi::OsString::from_wide(&path[..len as usize]));
            if canonical(&actual)? != canonical(expected)? || created(handle)? != creation {
                return Err(
                    "Server executable/creation time does not match the monitored process".into(),
                );
            }
            Ok(p)
        }
    }
    pub fn running(&self) -> bool {
        unsafe { WaitForSingleObject(self.handle, 0) == WAIT_TIMEOUT }
    }
    pub fn wait(&self, seconds: u64) -> bool {
        let start = Instant::now();
        while self.running() {
            if start.elapsed() >= Duration::from_secs(seconds) {
                return false;
            }
            std::thread::sleep(Duration::from_millis(200));
        }
        true
    }
    pub fn graceful_stop(&self, seconds: u64) -> Result<(), String> {
        if !self.running() {
            return Ok(());
        }
        unsafe {
            let mut job = 0;
            if IsProcessInJob(GetCurrentProcess(), std::ptr::null_mut(), &mut job) == 0 || job != 0
            {
                return Err(
                    "Updater is controlled by a job/panel; automatic shutdown refused".into(),
                );
            }
            FreeConsole();
            if AttachConsole(self.pid) == 0 {
                return Err(error(
                    "Cannot attach to server console; no forced shutdown will be used",
                ));
            }
            let mut ids = [0u32; 128];
            let n = GetConsoleProcessList(ids.as_mut_ptr(), ids.len() as u32);
            let exclusive = n > 0
                && n as usize <= ids.len()
                && ids[..n as usize]
                    .iter()
                    .all(|p| *p == self.pid || *p == std::process::id());
            if !exclusive {
                FreeConsole();
                return Err(
                    "Server console is shared with other processes; shutdown refused".into(),
                );
            }
            SetConsoleCtrlHandler(None, 1);
            let ok = GenerateConsoleCtrlEvent(CTRL_C_EVENT, 0) != 0;
            FreeConsole();
            SetConsoleCtrlHandler(None, 0);
            if !ok {
                return Err(error("GenerateConsoleCtrlEvent"));
            }
        }
        if self.wait(seconds) {
            Ok(())
        } else {
            Err("Server did not exit gracefully before the deadline; no DLL replaced and no forced kill".into())
        }
    }
}
pub fn canonical(p: &Path) -> Result<String, String> {
    p.canonicalize()
        .map(|p| p.to_string_lossy().to_lowercase())
        .map_err(|e| e.to_string())
}
pub fn wide(s: &OsStr) -> Vec<u16> {
    s.encode_wide().chain([0]).collect()
}
pub fn quote(s: &str) -> String {
    let mut out = String::from("\"");
    let mut slashes = 0;
    for c in s.chars() {
        if c == '\\' {
            slashes += 1;
            continue;
        }
        if c == '"' {
            out.push_str(&"\\".repeat(slashes * 2 + 1));
            out.push('"');
        } else {
            out.push_str(&"\\".repeat(slashes));
            out.push(c);
        }
        slashes = 0;
    }
    out.push_str(&"\\".repeat(slashes * 2));
    out.push('"');
    out
}
pub fn launch(exe: &Path, args: &[String], root: &Path) -> Result<Process, String> {
    unsafe {
        let exe_text = exe.to_str().ok_or("Non-Unicode server executable path")?;
        let command = std::iter::once(exe_text)
            .chain(args.iter().map(String::as_str))
            .map(quote)
            .collect::<Vec<_>>()
            .join(" ");
        let mut command = wide(OsStr::new(&command));
        let application = wide(exe.as_os_str());
        let cwd = wide(root.as_os_str());
        let mut startup: STARTUPINFOW = std::mem::zeroed();
        startup.cb = std::mem::size_of::<STARTUPINFOW>() as u32;
        startup.dwFlags = STARTF_USESHOWWINDOW;
        startup.wShowWindow = 0;
        let mut info: PROCESS_INFORMATION = std::mem::zeroed();
        if CreateProcessW(
            application.as_ptr(),
            command.as_mut_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            0,
            CREATE_NEW_CONSOLE,
            std::ptr::null(),
            cwd.as_ptr(),
            &startup,
            &mut info,
        ) == 0
        {
            return Err(error("Restart failed"));
        }
        CloseHandle(info.hThread);
        Ok(Process {
            handle: info.hProcess,
            pid: info.dwProcessId,
        })
    }
}
pub struct Lock(HANDLE);
impl Lock {
    pub fn acquire(root: &Path) -> Result<Option<Self>, String> {
        unsafe {
            let key = canonical(root)?
                .bytes()
                .fold(14695981039346656037u64, |h, b| {
                    (h ^ u64::from(b)).wrapping_mul(1099511628211)
                });
            let name = wide(OsStr::new(&format!("Local\\GuardianUpdater.{key:016x}")));
            let h = CreateMutexW(std::ptr::null(), 1, name.as_ptr());
            if h.is_null() {
                return Err(error("CreateMutex"));
            }
            if GetLastError() == ERROR_ALREADY_EXISTS {
                CloseHandle(h);
                return Ok(None);
            }
            Ok(Some(Self(h)))
        }
    }
}
impl Drop for Lock {
    fn drop(&mut self) {
        unsafe {
            ReleaseMutex(self.0);
            CloseHandle(self.0);
        }
    }
}
pub fn sha256(bytes: &[u8]) -> Result<String, String> {
    unsafe {
        let mut alg = std::ptr::null_mut();
        if BCryptOpenAlgorithmProvider(&mut alg, BCRYPT_SHA256_ALGORITHM, std::ptr::null(), 0) < 0 {
            return Err("Cannot open SHA-256 provider".into());
        }
        let mut hash = [0u8; 32];
        let ok = BCryptHash(
            alg,
            std::ptr::null(),
            0,
            bytes.as_ptr(),
            bytes.len().try_into().map_err(|_| "Input too large")?,
            hash.as_mut_ptr(),
            32,
        ) >= 0;
        BCryptCloseAlgorithmProvider(alg, 0);
        if !ok {
            return Err("SHA-256 failed".into());
        }
        Ok(hash.iter().map(|b| format!("{b:02x}")).collect())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn checksum_matches_known_vector() {
        assert_eq!(
            sha256(b"abc").unwrap(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
    #[test]
    fn restart_arguments_preserve_spaces_quotes_and_trailing_slashes() {
        assert_eq!(quote("simple"), "\"simple\"");
        assert_eq!(quote("a b"), "\"a b\"");
        assert_eq!(quote("x\\"), "\"x\\\\\"");
        assert_eq!(quote("a\"b"), "\"a\\\"b\"");
    }
    #[test]
    fn process_identity_rejects_self_and_bad_pid() {
        assert!(Process::open(std::process::id(), Path::new("."), 0).is_err());
        assert!(Process::open(0, Path::new("."), 0).is_err());
    }
}
