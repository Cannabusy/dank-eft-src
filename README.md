# Dank EFT (`dank-eft`)

A clean-slate, modular offline Escape from Tarkov internal framework written in **Rust** with **`egui`** + Direct3D 11.

## Architecture Principles

1. **Zero `il2cpp.h` Bloat**:
   - Instead of a multi-megabyte static header dump, `src/il2cpp/` dynamically resolves IL2CPP exports via pattern scanning and reflects classes, methods, and field offsets at runtime with thread-safe `(Il2CppClass*, field_name)` caching.
2. **Self-Contained `Feature` Trait**:
   - Every feature lives in its own focused module under `src/features/<category>/` and implements `Feature` (`on_tick`, `on_raid_exit`, `render_settings_ui`, `execute`).
   - Leaving a raid or transitioning maps automatically triggers `on_raid_exit()` on all registered features to reset state cleanly.
3. **GC-Safe Render-Thread Hook Initialization**:
   - Background threads never exit (preventing Unity Boehm GC `SuspendThread` crashes), and all `il2cpp` domain/class lookups happen on the D3D11 `Present` thread.

## Project Layout

```text
dank-eft/
├── Cargo.toml
├── .cargo/config.toml
└── src/
    ├── lib.rs                      # DllMain entry & GC-safe init thread
    ├── core/
    │   ├── auth.rs                 # DankBeat session pipe & atom verification
    │   ├── config.rs               # JSON persistence (%APPDATA%\DankEFT\config.json)
    │   ├── keybinds.rs             # Edge-triggered hotkeys & interactive key capture
    │   ├── logger.rs               # Timestamped file logger
    │   └── state.rs                # Shared atomic runtime state
    ├── memory/
    │   ├── ptr.rs                  # SEH-safe VirtualQuery pointer & Unity m_CachedPtr checks
    │   ├── pe.rs                   # PE section enumeration (.text, il2cpp, .pdata)
    │   ├── pattern.rs              # IDA wildcard pattern & prologue scanner
    │   └── detour.rs               # Ergonomic MinHook wrapper
    ├── il2cpp/
    │   ├── sigs.rs                 # Export signatures for GameAssembly.dll
    │   ├── types.rs                # Core IL2CPP & Unity math types
    │   └── api.rs                  # Cached dynamic class/method/field reflection
    ├── game/
    │   ├── constants.rs            # EFT WildSpawnType roles, layers, and enums
    │   ├── functions.rs            # Typed wrappers for core EFT & Unity methods
    │   ├── camera.rs               # FPS/Optic Camera & WorldToScreen helpers
    │   └── world.rs                # LocalPlayer, GameWorld, and AllAlivePlayersList
    ├── hooks/
    │   ├── dx11.rs                 # IDXGISwapChain::Present & ResizeBuffers detours
    │   ├── input.rs                # WndProc + EFT.InputSystem.InputManager cursor lock hooks
    │   ├── startup.rs              # In-process AC/BE neutralization, error suppression, stability
    │   ├── offline_raid.rs         # Forced PvE Offline raids & local map transitions
    │   └── player_hooks.rs         # Health, stamina, doors, gym, search, AI ignore, 3rd person, streamer
    ├── features/
    │   ├── mod.rs                  # Feature trait & FeatureRegistry lifecycle manager
    │   ├── player/                 # Phase 1: Complete Player feature suite
    │   ├── combat/                 # Stub ready for Phase 2 Combat features
    │   └── visuals/                # Stub ready for Phase 3 Visuals/ESP features
    └── ui/
        ├── mod.rs                  # Main egui window, sidebar, search, favorites, watermark
        ├── theme.rs                # Dark & emerald visual theme
        ├── win32_input.rs          # Win32 message translator for egui::RawInput
        └── d3d11_backend.rs        # Self-contained Direct3D 11 renderer for egui
```

## Building

```powershell
cargo build --release
```

The compiled DLL will be output to `target/x86_64-pc-windows-msvc/release/dank_eft.dll`.

