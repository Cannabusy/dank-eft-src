pub mod dx11;
pub mod input;
pub mod offline_raid;
pub mod player_hooks;
pub mod startup;

use std::sync::atomic::{AtomicBool, Ordering};

static GAME_HOOKS_INSTALLED: AtomicBool = AtomicBool::new(false);

/// Installs the D3D11 SwapChain hooks.
/// IL2CPP resolution and game method hooks are deferred until the first `Present` call
/// on the render thread so Unity's Boehm GC never sees an unregistered thread.
pub fn install() -> bool {
    dx11::install()
}

/// Called from `dx11::present_detour` on the render thread once `GameAssembly.dll` is ready.
pub fn ensure_game_hooks_installed() {
    if GAME_HOOKS_INSTALLED.load(Ordering::Acquire) {
        startup::tick_periodic();
        return;
    }

    if !crate::il2cpp::api::init() {
        return;
    }

    crate::game::functions::init();
    input::install_il2cpp_input_hooks();
    startup::install();
    offline_raid::install();
    player_hooks::install();

    // Apply initial streamer mode state if persisted in config
    let sm = crate::core::config::read(|cfg| cfg.player.streamer_mode);
    if sm {
        player_hooks::apply_streamer_mode(true);
    }

    GAME_HOOKS_INSTALLED.store(true, Ordering::Release);
    crate::info!("[hooks] All startup, offline raid, and player IL2CPP hooks installed");
}

pub fn uninstall() {
    input::restore_wndproc();
    unsafe {
        let _ = minhook::MinHook::disable_all_hooks();
    }
}

