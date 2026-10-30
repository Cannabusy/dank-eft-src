use crate::core::config::AppConfig;
use crate::features::{Feature, FeatureGroup};
use crate::game::functions::{health_set_damage_coeff, player_get_active_health_controller};
use crate::il2cpp::api::read_obj_field;

#[derive(Default)]
pub struct GodmodeFeature {
    was_active: bool,
    cached_damage_coeff: f32,
    cache_valid: bool,
}

impl Feature for GodmodeFeature {
    fn id(&self) -> &'static str {
        "player.godmode"
    }
    fn name(&self) -> &'static str {
        "God Mode"
    }
    fn group(&self) -> FeatureGroup {
        FeatureGroup::Survival
    }
    fn description(&self) -> &'static str {
        "Complete immunity to ballistic, fall, barbed wire, minefield, and sniper zone damage."
    }
    fn is_enabled(&self, cfg: &AppConfig) -> bool {
        cfg.player.godmode
    }
    fn set_enabled(&mut self, cfg: &mut AppConfig, enabled: bool) {
        cfg.player.godmode = enabled;
    }

    fn on_tick(&mut self, local_player: usize, cfg: &AppConfig) {
        unsafe {
            let hc = player_get_active_health_controller(local_player);
            if hc == 0 {
                return;
            }

            if cfg.player.godmode {
                if !self.cache_valid {
                    let cur = read_obj_field::<f32>(hc, "<DamageCoeff>k__BackingField").unwrap_or(1.0);
                    self.cached_damage_coeff = if cur < 0.0 { 1.0 } else { cur };
                    self.cache_valid = true;
                }
                health_set_damage_coeff(hc, -1.0);
                self.was_active = true;
            } else if self.was_active {
                let restore = if self.cache_valid {
                    self.cached_damage_coeff
                } else {
                    1.0
                };
                health_set_damage_coeff(hc, restore);
                self.was_active = false;
                self.cache_valid = false;
            }
        }
    }

    fn on_raid_exit(&mut self) {
        self.was_active = false;
        self.cache_valid = false;
    }
}

