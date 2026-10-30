use windows::Win32::System::Memory::{
    VirtualQuery, MEMORY_BASIC_INFORMATION, PAGE_EXECUTE_READ, PAGE_EXECUTE_READWRITE,
    PAGE_EXECUTE_WRITECOPY, PAGE_READONLY, PAGE_READWRITE, PAGE_WRITECOPY,
};

#[inline]
pub fn is_valid_address(addr: usize) -> bool {
    (0x10000..=0x7FFF_FFFF_FFFF).contains(&addr)
}

#[inline]
pub fn is_valid_ptr<T>(ptr: *const T) -> bool {
    is_valid_address(ptr as usize)
}

pub fn is_readable_memory(addr: usize, len: usize) -> bool {
    if !is_valid_address(addr) {
        return false;
    }
    unsafe {
        let mut mbi = MEMORY_BASIC_INFORMATION::default();
        let res = VirtualQuery(
            Some(addr as *const _),
            &mut mbi,
            std::mem::size_of::<MEMORY_BASIC_INFORMATION>(),
        );
        if res == 0 {
            return false;
        }
        let readable_mask = PAGE_READONLY.0
            | PAGE_READWRITE.0
            | PAGE_WRITECOPY.0
            | PAGE_EXECUTE_READ.0
            | PAGE_EXECUTE_READWRITE.0
            | PAGE_EXECUTE_WRITECOPY.0;
        if (mbi.Protect.0 & readable_mask) == 0 {
            return false;
        }
        let region_end = (mbi.BaseAddress as usize).saturating_add(mbi.RegionSize);
        addr.saturating_add(len) <= region_end
    }
}

#[inline]
pub unsafe fn read_val<T: Copy>(addr: usize) -> Option<T> {
    if !is_valid_address(addr) {
        return None;
    }
    Some(std::ptr::read_unaligned(addr as *const T))
}

#[inline]
pub unsafe fn write_val<T: Copy>(addr: usize, val: T) -> bool {
    if !is_valid_address(addr) {
        return false;
    }
    std::ptr::write_unaligned(addr as *mut T, val);
    true
}

/// Checks whether a managed UnityEngine.Object wrapper is alive (m_CachedPtr at +0x10 is valid)
#[inline]
pub fn is_unity_object_alive(obj: usize) -> bool {
    if !is_valid_address(obj) {
        return false;
    }
    unsafe {
        match read_val::<usize>(obj + 0x10) {
            Some(native_ptr) => is_valid_address(native_ptr),
            None => false,
        }
    }
}

