use std::ffi::CStr;
use windows::Win32::Foundation::HMODULE;
use windows::Win32::System::Diagnostics::Debug::{
    IMAGE_DIRECTORY_ENTRY_EXPORT, IMAGE_NT_HEADERS64,
};
use windows::Win32::System::SystemServices::{
    IMAGE_DOS_HEADER, IMAGE_DOS_SIGNATURE, IMAGE_EXPORT_DIRECTORY, IMAGE_NT_SIGNATURE,
};

/// Walks the PE export directory in-memory to resolve an exported function without calling GetProcAddress.
pub unsafe fn find_pe_export(module: HMODULE, export_name: &str) -> Option<usize> {
    if module.is_invalid() || module.0.is_null() || export_name.is_empty() {
        return None;
    }

    let base = module.0 as usize;
    let dos = &*(base as *const IMAGE_DOS_HEADER);
    if dos.e_magic != IMAGE_DOS_SIGNATURE {
        return None;
    }

    let nt = &*((base + dos.e_lfanew as usize) as *const IMAGE_NT_HEADERS64);
    if nt.Signature != IMAGE_NT_SIGNATURE {
        return None;
    }

    let export_dir_entry = nt.OptionalHeader.DataDirectory[IMAGE_DIRECTORY_ENTRY_EXPORT.0 as usize];
    if export_dir_entry.VirtualAddress == 0 || export_dir_entry.Size == 0 {
        return None;
    }

    let exports = &*((base + export_dir_entry.VirtualAddress as usize) as *const IMAGE_EXPORT_DIRECTORY);
    let names = std::slice::from_raw_parts(
        (base + exports.AddressOfNames as usize) as *const u32,
        exports.NumberOfNames as usize,
    );
    let ordinals = std::slice::from_raw_parts(
        (base + exports.AddressOfNameOrdinals as usize) as *const u16,
        exports.NumberOfNames as usize,
    );
    let funcs = std::slice::from_raw_parts(
        (base + exports.AddressOfFunctions as usize) as *const u32,
        exports.NumberOfFunctions as usize,
    );

    for (i, &name_rva) in names.iter().enumerate() {
        let name_ptr = (base + name_rva as usize) as *const i8;
        if let Ok(name_cstr) = CStr::from_ptr(name_ptr).to_str() {
            if name_cstr == export_name {
                let ord = ordinals[i] as usize;
                if ord >= funcs.len() {
                    continue;
                }
                let func_rva = funcs[ord];
                // Skip forwarded exports pointing inside the export directory
                if func_rva >= export_dir_entry.VirtualAddress
                    && func_rva < export_dir_entry.VirtualAddress + export_dir_entry.Size
                {
                    continue;
                }
                return Some(base + func_rva as usize);
            }
        }
    }

    None
}

