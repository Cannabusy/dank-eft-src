use crate::core::diagnostics;
use minhook::MinHook;
use std::sync::atomic::{AtomicUsize, Ordering};

pub struct Detour {
    target: AtomicUsize,
    trampoline: AtomicUsize,
}

impl Detour {
    pub const fn new() -> Self {
        Self {
            target: AtomicUsize::new(0),
            trampoline: AtomicUsize::new(0),
        }
    }

    pub unsafe fn create(&self, target_addr: usize, detour_fn: *const ()) -> bool {
        if target_addr == 0 || detour_fn.is_null() {
            return false;
        }
        if self.trampoline.load(Ordering::Acquire) != 0 {
            return true;
        }

        match MinHook::create_hook(target_addr as *mut _, detour_fn as *mut _) {
            Ok(orig) => {
                self.target.store(target_addr, Ordering::Release);
                self.trampoline.store(orig as usize, Ordering::Release);
                if MinHook::enable_hook(target_addr as *mut _).is_ok() {
                    true
                } else {
                    self.target.store(0, Ordering::Release);
                    self.trampoline.store(0, Ordering::Release);
                    false
                }
            }
            Err(_) => false,
        }
    }

    /// Creates and enables a MinHook detour while recording its resolution & activation
    /// status in `core::diagnostics` for patch-resilience monitoring.
    pub unsafe fn create_logged(
        &self,
        label: &'static str,
        target_addr: usize,
        detour_fn: *const (),
        critical: bool,
    ) -> bool {
        let ok = self.create(target_addr, detour_fn);
        diagnostics::record_hook(label, target_addr, ok, critical);
        ok
    }

    pub unsafe fn disable(&self) {
        let tgt = self.target.load(Ordering::Acquire);
        if tgt != 0 {
            let _ = MinHook::disable_hook(tgt as *mut _);
        }
    }

    #[inline]
    pub fn trampoline_ptr(&self) -> usize {
        self.trampoline.load(Ordering::Relaxed)
    }

    #[inline]
    pub fn is_active(&self) -> bool {
        self.trampoline.load(Ordering::Relaxed) != 0
    }
}
