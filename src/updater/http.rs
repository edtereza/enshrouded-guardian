use std::{
    ffi::c_void,
    ptr::{null, null_mut},
};
use windows_sys::Win32::Networking::WinHttp::*;
struct Handle(*mut c_void);
impl Drop for Handle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                WinHttpCloseHandle(self.0);
            }
        }
    }
}
fn w(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
pub fn get(url: &str, limit: usize, alive: impl Fn() -> bool) -> Result<Vec<u8>, String> {
    let tail = url.strip_prefix("https://").ok_or("HTTPS required")?;
    let (host, path) = tail.split_once('/').ok_or("Invalid HTTPS URL")?;
    if !matches!(host, "api.github.com" | "github.com") {
        return Err("Untrusted initial update host".into());
    }
    unsafe {
        let session = Handle(WinHttpOpen(
            w(concat!("Guardian-Updater/", env!("CARGO_PKG_VERSION"))).as_ptr(),
            WINHTTP_ACCESS_TYPE_DEFAULT_PROXY,
            null(),
            null(),
            0,
        ));
        if session.0.is_null() {
            return Err("WinHTTP session failed".into());
        }
        WinHttpSetTimeouts(session.0, 10000, 10000, 10000, 10000);
        let connection = Handle(WinHttpConnect(session.0, w(host).as_ptr(), 443, 0));
        if connection.0.is_null() {
            return Err("WinHTTP connection failed".into());
        }
        let request = Handle(WinHttpOpenRequest(
            connection.0,
            w("GET").as_ptr(),
            w(&format!("/{path}")).as_ptr(),
            null(),
            null(),
            null(),
            WINHTTP_FLAG_SECURE,
        ));
        if request.0.is_null() {
            return Err("WinHTTP request failed".into());
        }
        // Allow GitHub's signed HTTPS asset redirects, never downgrade to HTTP.
        let policy = WINHTTP_OPTION_REDIRECT_POLICY_DISALLOW_HTTPS_TO_HTTP;
        if WinHttpSetOption(
            request.0,
            WINHTTP_OPTION_REDIRECT_POLICY,
            &policy as *const _ as *const c_void,
            4,
        ) == 0
        {
            return Err("Cannot enforce secure redirect policy".into());
        }
        let headers = w("Accept: application/vnd.github+json\r\n");
        if WinHttpSendRequest(request.0, headers.as_ptr(), u32::MAX, null(), 0, 0, 0) == 0
            || WinHttpReceiveResponse(request.0, null_mut()) == 0
        {
            return Err("HTTPS update request failed".into());
        }
        let mut status = 0u32;
        let mut size = 4;
        if WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            null(),
            &mut status as *mut _ as *mut c_void,
            &mut size,
            null_mut(),
        ) == 0
            || status != 200
        {
            return Err(format!("Update HTTP status {status}"));
        }
        let mut body = Vec::new();
        let mut block = [0u8; 32768];
        loop {
            if !alive() {
                return Err("Server exited; update download canceled".into());
            }
            let mut read = 0;
            if WinHttpReadData(
                request.0,
                block.as_mut_ptr().cast(),
                block.len() as u32,
                &mut read,
            ) == 0
            {
                return Err("Update download interrupted".into());
            }
            if read == 0 {
                break;
            }
            if body.len() + read as usize > limit {
                return Err("Update asset exceeds size limit".into());
            }
            body.extend_from_slice(&block[..read as usize]);
        }
        Ok(body)
    }
}
