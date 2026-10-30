use std::ffi::CString;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use windows::core::{PCSTR, PCWSTR};
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::Networking::WinHttp::{
    WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest, WinHttpQueryHeaders,
    WinHttpReceiveResponse, WinHttpSendRequest, WINHTTP_ACCESS_TYPE_DEFAULT_PROXY,
    WINHTTP_FLAG_SECURE, WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_STATUS_CODE,
};
use windows::Win32::System::DataExchange::{GlobalAddAtomA, GlobalFindAtomA};
use windows::Win32::System::Memory::{MapViewOfFile, OpenFileMappingA, UnmapViewOfFile, FILE_MAP_READ};
use windows::Win32::System::Threading::{
    GetCurrentProcess, OpenEventA, SetEvent, TerminateProcess, EVENT_MODIFY_STATE,
};

static AUTHORIZED: AtomicBool = AtomicBool::new(false);
static STOP_HEARTBEAT: AtomicBool = AtomicBool::new(false);

const DISC_NAME: &str = "Local\\DankSessionDiscovery";
const HANDOFF_EVENT: &str = "Local\\DankHandoffDone";
const HANDOFF_ATOM: &str = "DankHandoffDone";
const API_HOST: &str = "dank.army";
const API_PATH: &str = "/api/index.php/app/v1/check";
const APP_ID: &str = "22d0ca4be7227e6a997c";
const MAX_NETWORK_DISRUPTION_SECS: u64 = 20;

struct SessionDiscovery {
    map_name: String,
    atom_name: String,
}

fn cstr_from_slice(bytes: &[u8]) -> String {
    let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    String::from_utf8_lossy(&bytes[..end]).into_owned()
}

fn discover_session() -> Option<SessionDiscovery> {
    unsafe {
        let name_c = CString::new(DISC_NAME).ok()?;
        let h_disc = OpenFileMappingA(FILE_MAP_READ.0, false, PCSTR(name_c.as_ptr() as *const u8)).ok()?;
        if h_disc.is_invalid() {
            return None;
        }

        let view = MapViewOfFile(h_disc, FILE_MAP_READ, 0, 0, 256);
        if view.Value.is_null() {
            let _ = CloseHandle(h_disc);
            return None;
        }

        let slice = std::slice::from_raw_parts(view.Value as *const u8, 132);
        let result = if &slice[0..4] == b"DNDC" {
            let map_name = cstr_from_slice(&slice[4..67]);
            let atom_name = cstr_from_slice(&slice[68..131]);
            if !map_name.is_empty() && !atom_name.is_empty() {
                Some(SessionDiscovery { map_name, atom_name })
            } else {
                None
            }
        } else {
            None
        };

        let _ = UnmapViewOfFile(view);
        let _ = CloseHandle(h_disc);
        result
    }
}

fn read_session_token(map_name: &str) -> Option<String> {
    unsafe {
        let map_c = CString::new(map_name).ok()?;
        let h_map = OpenFileMappingA(FILE_MAP_READ.0, false, PCSTR(map_c.as_ptr() as *const u8)).ok()?;
        if h_map.is_invalid() {
            return None;
        }

        let view = MapViewOfFile(h_map, FILE_MAP_READ, 0, 0, 64);
        if view.Value.is_null() {
            let _ = CloseHandle(h_map);
            return None;
        }

        let slice = std::slice::from_raw_parts(view.Value as *const u8, 64);
        let tok = cstr_from_slice(&slice[..63]);

        let _ = UnmapViewOfFile(view);
        let _ = CloseHandle(h_map);

        if tok.len() >= 16 {
            Some(tok)
        } else {
            None
        }
    }
}

pub fn verify() -> bool {
    AUTHORIZED.store(false, Ordering::SeqCst);

    let Some(disc) = discover_session() else {
        return false;
    };

    unsafe {
        let Ok(atom_c) = CString::new(disc.atom_name.as_str()) else {
            return false;
        };
        if GlobalFindAtomA(PCSTR(atom_c.as_ptr() as *const u8)) == 0 {
            return false;
        }
    }

    if read_session_token(&disc.map_name).is_none() {
        return false;
    }

    AUTHORIZED.store(true, Ordering::SeqCst);
    true
}

pub fn is_authorized() -> bool {
    AUTHORIZED.load(Ordering::Relaxed)
}

#[derive(PartialEq, Eq)]
enum HeartbeatResult {
    Success,
    Rejected,
    NetworkError,
}

fn wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn check_once(token: &str) -> HeartbeatResult {
    unsafe {
        let ua = wide_null("DankModule/1.0");
        let host = wide_null(API_HOST);
        let verb = wide_null("POST");
        let path = wide_null(API_PATH);

        let h_session = WinHttpOpen(
            PCWSTR(ua.as_ptr()),
            WINHTTP_ACCESS_TYPE_DEFAULT_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        );
        if h_session.is_null() {
            return HeartbeatResult::NetworkError;
        }

        let h_connect = WinHttpConnect(h_session, PCWSTR(host.as_ptr()), 443, 0);
        if h_connect.is_null() {
            let _ = WinHttpCloseHandle(h_session);
            return HeartbeatResult::NetworkError;
        }

        let h_req = WinHttpOpenRequest(
            h_connect,
            PCWSTR(verb.as_ptr()),
            PCWSTR(path.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            std::ptr::null(),
            WINHTTP_FLAG_SECURE,
        );
        if h_req.is_null() {
            let _ = WinHttpCloseHandle(h_connect);
            let _ = WinHttpCloseHandle(h_session);
            return HeartbeatResult::NetworkError;
        }

        let headers_str = format!(
            "Authorization: Bearer {}\r\nContent-Type: application/json\r\n",
            token
        );
        let headers_w = wide_null(&headers_str);
        let body = format!("{{\"app\":\"{}\",\"nonce\":\"hb\"}}", APP_ID);

        let sent = WinHttpSendRequest(
            h_req,
            Some(&headers_w[..headers_w.len() - 1]),
            Some(body.as_ptr() as *const _),
            body.len() as u32,
            body.len() as u32,
            0,
        )
        .is_ok();

        let mut result = HeartbeatResult::NetworkError;
        if sent && WinHttpReceiveResponse(h_req, std::ptr::null_mut()).is_ok() {
            let mut status: u32 = 0;
            let mut sz: u32 = std::mem::size_of::<u32>() as u32;
            if WinHttpQueryHeaders(
                h_req,
                WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
                PCWSTR::null(),
                Some(&mut status as *mut u32 as *mut _),
                &mut sz,
                std::ptr::null_mut(),
            )
            .is_ok()
            {
                result = match status {
                    200 => HeartbeatResult::Success,
                    401 | 403 | 404 => HeartbeatResult::Rejected,
                    _ => HeartbeatResult::NetworkError,
                };
            }
        }

        let _ = WinHttpCloseHandle(h_req);
        let _ = WinHttpCloseHandle(h_connect);
        let _ = WinHttpCloseHandle(h_session);
        result
    }
}

pub fn start_heartbeat() {
    STOP_HEARTBEAT.store(false, Ordering::SeqCst);
    std::thread::spawn(|| {
        let token = match discover_session().and_then(|d| read_session_token(&d.map_name)) {
            Some(tok) => tok,
            None => unsafe {
                let _ = TerminateProcess(GetCurrentProcess(), 0);
                return;
            },
        };

        // Signal Sentinel handoff completion
        unsafe {
            if let Ok(evt_c) = CString::new(HANDOFF_EVENT) {
                if let Ok(h_evt) = OpenEventA(EVENT_MODIFY_STATE, false, PCSTR(evt_c.as_ptr() as *const u8)) {
                    let _ = SetEvent(h_evt);
                    let _ = CloseHandle(h_evt);
                }
            }
            if let Ok(atom_c) = CString::new(HANDOFF_ATOM) {
                GlobalAddAtomA(PCSTR(atom_c.as_ptr() as *const u8));
            }
        }

        let mut active_failure_since: Option<Instant> = None;

        while !STOP_HEARTBEAT.load(Ordering::Relaxed) {
            let sleep_secs = if active_failure_since.is_some() { 2 } else { 60 };
            for _ in 0..sleep_secs {
                if STOP_HEARTBEAT.load(Ordering::Relaxed) {
                    return;
                }
                std::thread::sleep(Duration::from_secs(1));
            }

            match check_once(&token) {
                HeartbeatResult::Success => {
                    active_failure_since = None;
                }
                HeartbeatResult::Rejected => unsafe {
                    let _ = TerminateProcess(GetCurrentProcess(), 0);
                    return;
                },
                HeartbeatResult::NetworkError => {
                    let start = *active_failure_since.get_or_insert_with(Instant::now);
                    if start.elapsed().as_secs() >= MAX_NETWORK_DISRUPTION_SECS {
                        unsafe {
                            let _ = TerminateProcess(GetCurrentProcess(), 0);
                        }
                        return;
                    }
                }
            }
        }
    });
}

pub fn stop_heartbeat() {
    STOP_HEARTBEAT.store(true, Ordering::SeqCst);
}

