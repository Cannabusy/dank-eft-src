use crate::core::state;
use crate::features;
use crate::hooks::{self, input};
use crate::memory::detour::Detour;
use crate::ui;
use parking_lot::Mutex;
use std::ffi::c_void;
use std::sync::atomic::Ordering;
use windows::core::{w, Interface, HRESULT};
use windows::Win32::Foundation::{HINSTANCE, HMODULE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Direct3D::{D3D_DRIVER_TYPE_HARDWARE, D3D_FEATURE_LEVEL_11_0};
use windows::Win32::Graphics::Direct3D11::{
    D3D11CreateDeviceAndSwapChain, ID3D11Device, ID3D11DeviceContext, ID3D11RenderTargetView,
    ID3D11Texture2D, D3D11_CREATE_DEVICE_FLAG, D3D11_SDK_VERSION,
};
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_FORMAT, DXGI_FORMAT_R8G8B8A8_UNORM, DXGI_MODE_DESC, DXGI_SAMPLE_DESC,
};
use windows::Win32::Graphics::Dxgi::{
    IDXGISwapChain, DXGI_SWAP_CHAIN_DESC, DXGI_SWAP_CHAIN_FLAG_ALLOW_MODE_SWITCH,
    DXGI_SWAP_EFFECT_DISCARD, DXGI_USAGE_RENDER_TARGET_OUTPUT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, RegisterClassExW, UnregisterClassW,
    CS_HREDRAW, CS_VREDRAW, WINDOW_EX_STYLE, WNDCLASSEXW, WS_OVERLAPPEDWINDOW,
};

static PRESENT_DETOUR: Detour = Detour::new();
static RESIZE_BUFFERS_DETOUR: Detour = Detour::new();

struct Dx11RenderState {
    device: Option<ID3D11Device>,
    context: Option<ID3D11DeviceContext>,
    rtv: Option<ID3D11RenderTargetView>,
}

static RENDER_STATE: Mutex<Dx11RenderState> = Mutex::new(Dx11RenderState {
    device: None,
    context: None,
    rtv: None,
});

unsafe extern "system" fn dummy_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

unsafe fn get_swapchain_vtable_targets() -> Option<(usize, usize)> {
    let hinst: HINSTANCE = GetModuleHandleW(None).ok()?.into();
    let class_name = w!("DankEftDummyDX11");

    let wc = WNDCLASSEXW {
        cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
        style: CS_HREDRAW | CS_VREDRAW,
        lpfnWndProc: Some(dummy_wndproc),
        hInstance: hinst,
        lpszClassName: class_name,
        ..Default::default()
    };
    let _ = RegisterClassExW(&wc);

    let hwnd = CreateWindowExW(
        WINDOW_EX_STYLE(0),
        class_name,
        w!("DankEftDummy"),
        WS_OVERLAPPEDWINDOW,
        0,
        0,
        100,
        100,
        None,
        None,
        hinst,
        None,
    )
    .ok()?;

    let sd = DXGI_SWAP_CHAIN_DESC {
        BufferCount: 1,
        BufferDesc: DXGI_MODE_DESC {
            Width: 100,
            Height: 100,
            Format: DXGI_FORMAT_R8G8B8A8_UNORM,
            ..Default::default()
        },
        BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
        OutputWindow: hwnd,
        SampleDesc: DXGI_SAMPLE_DESC {
            Count: 1,
            Quality: 0,
        },
        Windowed: true.into(),
        SwapEffect: DXGI_SWAP_EFFECT_DISCARD,
        Flags: DXGI_SWAP_CHAIN_FLAG_ALLOW_MODE_SWITCH.0 as u32,
    };

    let feature_levels = [D3D_FEATURE_LEVEL_11_0];
    let mut swap_chain: Option<IDXGISwapChain> = None;
    let mut device: Option<ID3D11Device> = None;
    let mut context: Option<ID3D11DeviceContext> = None;

    let hr = D3D11CreateDeviceAndSwapChain(
        None,
        D3D_DRIVER_TYPE_HARDWARE,
        HMODULE::default(),
        D3D11_CREATE_DEVICE_FLAG(0),
        Some(&feature_levels),
        D3D11_SDK_VERSION,
        Some(&sd),
        Some(&mut swap_chain),
        Some(&mut device),
        None,
        Some(&mut context),
    );

    if hr.is_err() {
        let _ = DestroyWindow(hwnd);
        let _ = UnregisterClassW(class_name, hinst);
        return None;
    }

    let sc = swap_chain?;
    let vtable = *(sc.as_raw() as *const *const usize);
    let present_addr = *vtable.add(8);
    let resize_addr = *vtable.add(13);

    drop(context);
    drop(device);
    drop(sc);
    let _ = DestroyWindow(hwnd);
    let _ = UnregisterClassW(class_name, hinst);

    Some((present_addr, resize_addr))
}

pub fn install() -> bool {
    unsafe {
        while GetModuleHandleW(w!("d3d11.dll")).is_err()
            || GetModuleHandleW(w!("dxgi.dll")).is_err()
        {
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        std::thread::sleep(std::time::Duration::from_millis(5000));

        let Some((present_addr, resize_addr)) = get_swapchain_vtable_targets() else {
            crate::error!("[dx11] Failed to resolve IDXGISwapChain vtable");
            return false;
        };

        let ok_present = PRESENT_DETOUR.create(present_addr, present_detour as *const ());
        let ok_resize =
            RESIZE_BUFFERS_DETOUR.create(resize_addr, resize_buffers_detour as *const ());

        crate::info!(
            "[dx11] SwapChain hooks installed (Present=0x{:X} [{}], ResizeBuffers=0x{:X} [{}])",
            present_addr,
            ok_present,
            resize_addr,
            ok_resize
        );
        ok_present
    }
}

unsafe extern "system" fn resize_buffers_detour(
    swap_chain: *mut c_void,
    buffer_count: u32,
    width: u32,
    height: u32,
    new_format: DXGI_FORMAT,
    flags: u32,
) -> HRESULT {
    {
        let mut st = RENDER_STATE.lock();
        if let Some(ref ctx) = st.context {
            ctx.OMSetRenderTargets(None, None);
        }
        st.rtv = None;
    }
    type FnResize =
        unsafe extern "system" fn(*mut c_void, u32, u32, u32, DXGI_FORMAT, u32) -> HRESULT;
    let orig: FnResize = std::mem::transmute(RESIZE_BUFFERS_DETOUR.trampoline_ptr());
    orig(swap_chain, buffer_count, width, height, new_format, flags)
}

unsafe extern "system" fn present_detour(
    swap_chain_ptr: *mut c_void,
    sync_interval: u32,
    flags: u32,
) -> HRESULT {
    let sc = IDXGISwapChain::from_raw_borrowed(&swap_chain_ptr);
    if let Some(swap_chain) = sc {
        // 1. Lazily initialize IL2CPP & game hooks on the render thread
        hooks::ensure_game_hooks_installed();
        crate::il2cpp::api::attach_current_thread();

        if crate::core::auth::is_authorized() {
            // 2. Ensure D3D11 device, context, RTV, and WndProc are initialized
            let mut ready = false;
            let mut hwnd_out = HWND::default();
            if let Ok(desc) = swap_chain.GetDesc() {
                hwnd_out = desc.OutputWindow;
                if !hwnd_out.0.is_null() {
                    state::GAME_WINDOW_HWND.store(hwnd_out.0 as usize, Ordering::Relaxed);
                    input::ensure_wndproc_installed(hwnd_out);
                }
            }

            {
                let mut st = RENDER_STATE.lock();
                if st.device.is_none() {
                    if let Ok(dev) = swap_chain.GetDevice::<ID3D11Device>() {
                        if let Ok(ctx) = dev.GetImmediateContext() {
                            ui::init_d3d11(&dev);
                            st.device = Some(dev);
                            st.context = Some(ctx);
                        }
                    }
                }

                if st.rtv.is_none() {
                    if let Some(ref dev) = st.device {
                        if let Ok(back_buffer) = swap_chain.GetBuffer::<ID3D11Texture2D>(0) {
                            let mut rtv: Option<ID3D11RenderTargetView> = None;
                            if dev
                                .CreateRenderTargetView(&back_buffer, None, Some(&mut rtv))
                                .is_ok()
                            {
                                st.rtv = rtv;
                            }
                        }
                    }
                }

                if st.device.is_some() && st.context.is_some() && st.rtv.is_some() {
                    ready = true;
                }
            }

            // 3. Tick all features on the same thread as overlay/menu rendering (matching Tegridy-Cocaine)
            features::REGISTRY.lock().tick();

            // 4. Render egui UI & overlays
            if ready {
                let st = RENDER_STATE.lock();
                if let (Some(ref dev), Some(ref ctx), Some(ref rtv)) =
                    (&st.device, &st.context, &st.rtv)
                {
                    ui::render_frame(dev, ctx, rtv, hwnd_out);
                }
            }
        }
    }

    type FnPresent = unsafe extern "system" fn(*mut c_void, u32, u32) -> HRESULT;
    let orig: FnPresent = std::mem::transmute(PRESENT_DETOUR.trampoline_ptr());
    orig(swap_chain_ptr, sync_interval, flags)
}

