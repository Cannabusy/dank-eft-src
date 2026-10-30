pub mod core;
pub mod features;
pub mod game;
pub mod hooks;
pub mod il2cpp;
pub mod memory;
pub mod ui;

use std::ffi::c_void;
use windows::Win32::Foundation::{BOOL, HINSTANCE, TRUE};
use windows::Win32::System::LibraryLoader::DisableThreadLibraryCalls;
use windows::Win32::System::SystemServices::{DLL_PROCESS_ATTACH, DLL_PROCESS_DETACH};
use windows::Win32::System::Threading::{
    CreateThread, Sleep, INFINITE, LPTHREAD_START_ROUTINE, THREAD_CREATION_FLAGS,
};

unsafe extern "system" fn init_thread(_param: *mut c_void) -> u32 {
    core::logger::init();
    crate::info!("==================================================");
    crate::info!("  DANK EFT - Clean Modular Framework (Rust+egui)  ");
    crate::info!("==================================================");

    if !core::auth::verify() {
        crate::error!("[auth] Session verification failed; aborting initialization.");
        // Keep thread alive indefinitely so Unity's Boehm GC never panics on a dead thread handle.
        loop {
            Sleep(INFINITE);
        }
    }
    core::auth::start_heartbeat();

    core::config::init();

    if !hooks::install() {
        crate::error!("[init] Failed to install D3D11 SwapChain hooks.");
    }

    // Unity's Boehm GC enumerates all OS threads in the process and calls SuspendThread.
    // Never allow this thread to terminate.
    loop {
        Sleep(INFINITE);
    }
}

#[no_mangle]
#[allow(non_snake_case)]
pub unsafe extern "system" fn DllMain(
    hinst_dll: HINSTANCE,
    fdw_reason: u32,
    _lpv_reserved: *const c_void,
) -> BOOL {
    match fdw_reason {
        DLL_PROCESS_ATTACH => {
            core::tls::init(hinst_dll);
            let _ = DisableThreadLibraryCalls(hinst_dll);
            let routine: LPTHREAD_START_ROUTINE = Some(init_thread);
            let _ = CreateThread(
                None,
                0,
                routine,
                None,
                THREAD_CREATION_FLAGS(0),
                None,
            );
        }
        DLL_PROCESS_DETACH => {
            core::auth::stop_heartbeat();
            hooks::uninstall();
        }
        _ => {}
    }
    TRUE
}

