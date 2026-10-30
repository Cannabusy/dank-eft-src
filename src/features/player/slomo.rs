use crate::core::config::AppConfig;
use crate::features::{Feature, FeatureGroup};
use crate::il2cpp::api::{resolve_icall, resolve_method_code};
use std::ffi::c_void;
use std::sync::atomic::{AtomicUsize, Ordering};

static FN_SET_TIME_SCALE: AtomicUsize = AtomicUsize::new(0);
static FN_SET_FIXED_DELTA_TIME: AtomicUsize = AtomicUsize::new(0);

pub struct SlomoFeature {
    was_active: bool,
    last_applied_scale: f32,
}

impl Default for SlomoFeature {
    fn default() -> Self {
        Self {
            was_active: false,
            last_applied_scale: 1.0,
        }
    }
}

fn ensure_resolved() -> usize {
    let cur = FN_SET_TIME_SCALE.load(Ordering::Relaxed);
    if cur != 0 {
        return cur;
    }

    let mut set_ts = resolve_icall("UnityEngine.Time::set_timeScale") as usize;
    let mut set_fdt = resolve_icall("UnityEngine.Time::set_fixedDeltaTime") as usize;

    if set_ts == 0 {
        set_ts = resolve_method_code("UnityEngine", "Time", "set_timeScale", 1);
    }
    if set_fdt == 0 {
        set_fdt = resolve_method_code("UnityEngine", "Time", "set_fixedDeltaTime", 1);
    }

    if set_ts != 0 {
        FN_SET_TIME_SCALE.store(set_ts, Ordering::Relaxed);
    }
    if set_fdt != 0 {
        FN_SET_FIXED_DELTA_TIME.store(set_fdt, Ordering::Relaxed);
    }
    set_ts
}

fn apply_time_scale(scale: f32) {
    let set_ts = ensure_resolved();
    if set_ts == 0 {
        return;
    }
    let safe_scale = scale.clamp(0.01, 5.0);
    unsafe {
        type FnSet = unsafe extern "C" fn(f32, *const c_void);
        let f_ts: FnSet = std::mem::transmute(set_ts);
        f_ts(safe_scale, std::ptr::null());

        let set_fdt = FN_SET_FIXED_DELTA_TIME.load(Ordering::Relaxed);
        if set_fdt != 0 {
            let fixed_dt = if safe_scale >= 1.0 {
                0.02
            } else {
                (0.02 * safe_scale).max(0.008)
            };
            let f_fdt: FnSet = std::mem::transmute(set_fdt);
            f_fdt(fixed_dt, std::ptr::null());
        }
    }
}

impl Feature for SlomoFeature {
    fn id(&self) -> &'static str {
        "player.slomo"
    }
    fn name(&self) -> &'static str {
        "Slo-Mo"
    }
    fn group(&self) -> FeatureGroup {
        FeatureGroup::TimeAndPhysics
    }
    fn description(&self) -> &'static str {
        "Slow down or speed up raid time with synchronized audio pitch scaling."
    }
    fn is_enabled(&self, cfg: &AppConfig) -> bool {
        cfg.player.slomo
    }
    fn set_enabled(&mut self, cfg: &mut AppConfig, enabled: bool) {
        cfg.player.slomo = enabled;
    }
    fn has_settings_ui(&self) -> bool {
        true
    }

    fn render_settings_ui(&mut self, ui: &mut egui::Ui, cfg: &mut AppConfig) -> bool {
        let mut changed = false;
        ui.horizontal(|ui| {
            ui.label("Time Scale:");
            changed |= ui
                .add(
                    egui::Slider::new(&mut cfg.player.slomo_scale, 0.05..=2.0)
                        .suffix("x")
                        .step_by(0.05),
                )
                .changed();
        });
        ui.horizontal(|ui| {
            ui.label("Presets:");
            for (label, val) in [
                ("0.10x", 0.10f32),
                ("0.25x", 0.25f32),
                ("0.50x", 0.50f32),
                ("1.00x", 1.00f32),
            ] {
                if ui.small_button(label).clicked() {
                    cfg.player.slomo_scale = val;
                    changed = true;
                }
            }
        });
        changed |= ui
            .checkbox(
                &mut cfg.player.slomo_pitch_audio,
                "Synchronize Audio Pitch",
            )
            .changed();
        changed
    }

    fn on_tick(&mut self, _local_player: usize, cfg: &AppConfig) {
        if cfg.player.slomo {
            let target = cfg.player.slomo_scale.clamp(0.01, 5.0);
            if !self.was_active || (self.last_applied_scale - target).abs() > 0.001 {
                apply_time_scale(target);
                self.last_applied_scale = target;
                self.was_active = true;
            }
        } else if self.was_active {
            apply_time_scale(1.0);
            self.was_active = false;
            self.last_applied_scale = 1.0;
        }
    }

    fn on_raid_exit(&mut self) {
        if self.was_active {
            apply_time_scale(1.0);
            self.was_active = false;
            self.last_applied_scale = 1.0;
        }
    }
}

