use crate::core::config::AppConfig;
use crate::features::{Feature, FeatureGroup};

pub struct InfiniteStaminaFeature;

impl Feature for InfiniteStaminaFeature {
    fn id(&self) -> &'static str {
        "player.inf_stamina"
    }
    fn name(&self) -> &'static str {
        "Infinite Stamina"
    }
    fn group(&self) -> FeatureGroup {
        FeatureGroup::Survival
    }
    fn description(&self) -> &'static str {
        "Eliminates physical and arm stamina drain when sprinting, jumping, or aiming."
    }
    fn is_enabled(&self, cfg: &AppConfig) -> bool {
        cfg.player.inf_stamina
    }
    fn set_enabled(&mut self, cfg: &mut AppConfig, enabled: bool) {
        cfg.player.inf_stamina = enabled;
    }
}

pub struct NoFoodWaterDrainFeature;

impl Feature for NoFoodWaterDrainFeature {
    fn id(&self) -> &'static str {
        "player.no_food_water_drain"
    }
    fn name(&self) -> &'static str {
        "No Food/Water Drain"
    }
    fn group(&self) -> FeatureGroup {
        FeatureGroup::Survival
    }
    fn description(&self) -> &'static str {
        "Prevents negative energy and hydration drain while allowing positive consumption."
    }
    fn is_enabled(&self, cfg: &AppConfig) -> bool {
        cfg.player.no_food_water_drain
    }
    fn set_enabled(&mut self, cfg: &mut AppConfig, enabled: bool) {
        cfg.player.no_food_water_drain = enabled;
    }
}

