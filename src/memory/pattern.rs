use std::ffi::CString;
use windows::core::PCSTR;
use windows::Win32::System::LibraryLoader::GetModuleHandleA;
use windows::Win32::System::ProcessStatus::{GetModuleInformation, MODULEINFO};
use windows::Win32::System::Threading::GetCurrentProcess;

pub fn parse_ida_pattern(pattern: &str) -> Vec<Option<u8>> {
    pattern
        .split_whitespace()
        .map(|tok| {
            if tok == "?" || tok == "??" {
                None
            } else {
                u8::from_str_radix(tok, 16).ok()
            }
        })
        .collect()
}

pub fn find_pattern(module_name: &str, pattern: &str) -> Option<usize> {
    let bytes = parse_ida_pattern(pattern);
    if bytes.is_empty() {
        return None;
    }

    unsafe {
        let mod_c = CString::new(module_name).ok()?;
        let h_mod = GetModuleHandleA(PCSTR(mod_c.as_ptr() as *const u8)).ok()?;
        if h_mod.is_invalid() || h_mod.0.is_null() {
            return None;
        }

        let mut mod_info = MODULEINFO::default();
        if GetModuleInformation(
            GetCurrentProcess(),
            h_mod,
            &mut mod_info,
            std::mem::size_of::<MODULEINFO>() as u32,
        )
        .is_err()
        {
            return None;
        }

        let base = mod_info.lpBaseOfDll as usize;
        let size = mod_info.SizeOfImage as usize;
        if size < bytes.len() {
            return None;
        }

        let hay = std::slice::from_raw_parts(base as *const u8, size);
        let pat_len = bytes.len();

        'outer: for i in 0..=(size - pat_len) {
            for (j, &b) in bytes.iter().enumerate() {
                if let Some(expected) = b {
                    if hay[i + j] != expected {
                        continue 'outer;
                    }
                }
            }
            return Some(base + i);
        }

        None
    }
}

