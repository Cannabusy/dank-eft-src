use once_cell::sync::Lazy;
use parking_lot::Mutex;

#[derive(Debug, Clone)]
pub struct HookStatus {
    pub label: &'static str,
    pub target_addr: usize,
    pub active: bool,
    pub critical: bool,
}

#[derive(Default)]
pub struct DiagnosticsRegistry {
    pub hooks: Vec<HookStatus>,
}

static DIAGNOSTICS: Lazy<Mutex<DiagnosticsRegistry>> =
    Lazy::new(|| Mutex::new(DiagnosticsRegistry::default()));

pub fn record_hook(label: &'static str, target_addr: usize, active: bool, critical: bool) {
    if active {
        crate::info!("[hooks] Installed {} -> 0x{:X}", label, target_addr);
    } else if critical {
        crate::error!("[diagnostics] CRITICAL hook failed to resolve/install: {}", label);
    } else {
        crate::warn!("[diagnostics] Optional hook failed to resolve/install: {}", label);
    }
    let mut reg = DIAGNOSTICS.lock();
    if let Some(existing) = reg.hooks.iter_mut().find(|h| h.label == label) {
        existing.target_addr = target_addr;
        existing.active = active;
        existing.critical = critical;
    } else {
        reg.hooks.push(HookStatus {
            label,
            target_addr,
            active,
            critical,
        });
    }
}

pub fn summary() -> (usize, usize, usize) {
    let reg = DIAGNOSTICS.lock();
    let total = reg.hooks.len();
    let active = reg.hooks.iter().filter(|h| h.active).count();
    let critical_failed = reg
        .hooks
        .iter()
        .filter(|h| h.critical && !h.active)
        .count();
    (active, total, critical_failed)
}

pub fn failed_hooks() -> Vec<&'static str> {
    let reg = DIAGNOSTICS.lock();
    reg.hooks
        .iter()
        .filter(|h| !h.active)
        .map(|h| h.label)
        .collect()
}

