use crate::core::config::AppConfig;
use crate::features::{Feature, FeatureGroup};
use crate::il2cpp::api::{find_class, resolve_icall, resolve_method_code, write_static_field};
use crate::il2cpp::types::Vector3;
use std::sync::atomic::{AtomicUsize, Ordering};

static FN_SET_GRAVITY_INJECTED: AtomicUsize = AtomicUsize::new(0);
static FN_GET_GRAVITY_INJECTED: AtomicUsize = AtomicUsize::new(0);

pub struct GravityEditorFeature {
    was_active: bool,
    last_applied_y: f32,
    orig_gravity: Vector3,
    cached_orig: bool,
}

impl Default for GravityEditorFeature {
    fn default() -> Self {
        Self {
            was_active: false,
            last_applied_y: -9.81,
            orig_gravity: Vector3::new(0.0, -9.81, 0.0),
            cached_orig: false,
        }
    }
}

fn ensure_resolved() -> usize {
    let cur = FN_SET_GRAVITY_INJECTED.load(Ordering::Relaxed);
    if cur != 0 {
        return cur;
    }

    let mut set_g = resolve_icall("UnityEngine.Physics::set_gravity_Injected") as usize;
    let mut get_g = resolve_icall("UnityEngine.Physics::get_gravity_Injected") as usize;
    if set_g == 0 {
        set_g = resolve_method_code("UnityEngine", "Physics", "set_gravity_Injected", 1);
    }
    if get_g == 0 {
        get_g = resolve_method_code("UnityEngine", "Physics", "get_gravity_Injected", 1);
    }

    if set_g != 0 {
        FN_SET_GRAVITY_INJECTED.store(set_g, Ordering::Relaxed);
    }
    if get_g != 0 {
        FN_GET_GRAVITY_INJECTED.store(get_g, Ordering::Relaxed);
    }
    set_g
}

unsafe fn set_player_gravity(y: f32) {
    let klass = find_class("EFT", "MovementState");
    if !klass.is_null() {
        write_static_field(klass, "G", Vector3::new(0.0, y, 0.0));
        write_static_field(klass, "G_y", y);
    }
}

unsafe fn set_physics_gravity(g: &Vector3) {
    let addr = ensure_resolved();
    if addr != 0 {
        type FnSet = unsafe extern "C" fn(*const Vector3, usize);
        let f: FnSet = std::mem::transmute(addr);
        f(g as *const Vector3, 0);
    }
}

impl Feature for GravityEditorFeature {
    fn id(&self) -> &'static str {
        "player.gravity_editor"
    }
    fn name(&self) -> &'static str {
        "Gravity Editor"
    }
    fn group(&self) -> FeatureGroup {
        FeatureGroup::TimeAndPhysics
    }
    fn description(&self) -> &'static str {
        "Adjust world physics and player jump/fall gravity (Zero-G, Moon, Low-G, Earth)."
    }
    fn is_enabled(&self, cfg: &AppConfig) -> bool {
        cfg.player.gravity_editor
    }
    fn set_enabled(&mut self, cfg: &mut AppConfig, enabled: bool) {
        cfg.player.gravity_editor = enabled;
    }
    fn has_settings_ui(&self) -> bool {
        true
    }

    fn render_settings_ui(&mut self, ui: &mut egui::Ui, cfg: &mut AppConfig) -> bool {
        let mut changed = false;
        ui.horizontal(|ui| {
            ui.label("Vertical Gravity:");
            changed |= ui
                .add(
                    egui::Slider::new(&mut cfg.player.gravity_y, -25.0..=5.0)
                        .suffix(" m/s²"),
                )
                .changed();
        });
        ui.horizontal_wrapped(|ui| {
            ui.label("Presets:");
            for (label, val) in [
                ("Zero-G (0.0)", 0.0f32),
                ("Moon (-1.62)", -1.62f32),
                ("Low-G (-3.5)", -3.50f32),
                ("Earth (-9.81)", -9.81f32),
            ] {
                if ui.small_button(label).clicked() {
                    cfg.player.gravity_y = val;
                    changed = true;
                }
            }
        });
        changed |= ui
            .checkbox(
                &mut cfg.player.gravity_affect_physics,
                "Affect World Physics (Ragdolls / Debris)",
            )
            .changed();
        changed |= ui
            .checkbox(
                &mut cfg.player.gravity_affect_player,
                "Affect Player Movement (Jumps / Falling)",
            )
            .changed();
        changed
    }

    fn on_tick(&mut self, _local_player: usize, cfg: &AppConfig) {
        if !cfg.player.gravity_editor && !self.was_active {
            return;
        }
        unsafe {
            ensure_resolved();
            if !self.cached_orig {
                let get_g = FN_GET_GRAVITY_INJECTED.load(Ordering::Relaxed);
                if get_g != 0 {
                    type FnGet = unsafe extern "C" fn(*mut Vector3, usize);
                    let f: FnGet = std::mem::transmute(get_g);
                    f(&mut self.orig_gravity, 0);
                }
                self.cached_orig = true;
            }

            if cfg.player.gravity_editor {
                let target_y = cfg.player.gravity_y;
                if !self.was_active || (self.last_applied_y - target_y).abs() > 0.01 {
                    let g = Vector3::new(0.0, target_y, 0.0);
                    if cfg.player.gravity_affect_physics {
                        set_physics_gravity(&g);
                    }
                    if cfg.player.gravity_affect_player {
                        set_player_gravity(target_y);
                    }
                    self.was_active = true;
                    self.last_applied_y = target_y;
                }
            } else if self.was_active {
                set_physics_gravity(&self.orig_gravity);
                set_player_gravity(-9.81);
                self.was_active = false;
                self.last_applied_y = -9.81;
            }
        }
    }

    fn on_raid_exit(&mut self) {
        if self.was_active {
            unsafe {
                set_physics_gravity(&self.orig_gravity);
                set_player_gravity(-9.81);
            }
            self.was_active = false;
            self.last_applied_y = -9.81;
        }
    }
}

