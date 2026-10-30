use crate::core::config::AppConfig;
use crate::features::{Feature, FeatureGroup};

pub struct AiIgnoreFeature;

impl Feature for AiIgnoreFeature {
    fn id(&self) -> &'static str {
        "player.ai_ignore"
    }

    fn name(&self) -> &'static str {
        "AI Ignore Player"
    }

    fn group(&self) -> FeatureGroup {
        FeatureGroup::Utility
    }

    fn description(&self) -> &'static str {
        "Prevents bots from spotting, tracking, or setting you as their GoalEnemy."
    }

    fn is_enabled(&self, cfg: &AppConfig) -> bool {
        cfg.player.ai_ignore
    }

    fn set_enabled(&mut self, cfg: &mut AppConfig, enabled: bool) {
        cfg.player.ai_ignore = enabled;
    }
}

pub struct InstantSearchFeature;

impl Feature for InstantSearchFeature {
    fn id(&self) -> &'static str {
        "player.instant_search"
    }

    fn name(&self) -> &'static str {
        "Instant Container Search"
    }

    fn group(&self) -> FeatureGroup {
        FeatureGroup::Utility
    }

    fn description(&self) -> &'static str {
        "Reveals all container slots and items immediately upon opening."
    }

    fn is_enabled(&self, cfg: &AppConfig) -> bool {
        cfg.player.instant_search
    }

    fn set_enabled(&mut self, cfg: &mut AppConfig, enabled: bool) {
        cfg.player.instant_search = enabled;
    }
}

pub struct LuckySearchFeature;

impl Feature for LuckySearchFeature {
    fn id(&self) -> &'static str {
        "player.lucky_search"
    }

    fn name(&self) -> &'static str {
        "Elite Lucky Search"
    }

    fn group(&self) -> FeatureGroup {
        FeatureGroup::Utility
    }

    fn description(&self) -> &'static str {
        "Forces 100% elite attention lucky search roll chance."
    }

    fn is_enabled(&self, cfg: &AppConfig) -> bool {
        cfg.player.lucky_search
    }

    fn set_enabled(&mut self, cfg: &mut AppConfig, enabled: bool) {
        cfg.player.lucky_search = enabled;
    }
}

pub struct BreachDoorFeature;

impl Feature for BreachDoorFeature {
    fn id(&self) -> &'static str {
        "player.breach_any_door"
    }

    fn name(&self) -> &'static str {
        "Kick Open Any Door"
    }

    fn group(&self) -> FeatureGroup {
        FeatureGroup::Utility
    }

    fn description(&self) -> &'static str {
        "Forces Door.BreachSuccessRoll to always return true."
    }

    fn is_enabled(&self, cfg: &AppConfig) -> bool {
        cfg.player.breach_any_door
    }

    fn set_enabled(&mut self, cfg: &mut AppConfig, enabled: bool) {
        cfg.player.breach_any_door = enabled;
    }
}

pub struct GymSucceedFeature;

impl Feature for GymSucceedFeature {
    fn id(&self) -> &'static str {
        "player.gym_always_succeed"
    }

    fn name(&self) -> &'static str {
        "Hideout Gym Auto-Succeed"
    }

    fn group(&self) -> FeatureGroup {
        FeatureGroup::Utility
    }

    fn description(&self) -> &'static str {
        "Automatically succeeds every Hideout gym workout QTE."
    }

    fn is_enabled(&self, cfg: &AppConfig) -> bool {
        cfg.player.gym_always_succeed
    }

    fn set_enabled(&mut self, cfg: &mut AppConfig, enabled: bool) {
        cfg.player.gym_always_succeed = enabled;
    }
}

pub struct ShiftClickDeleteFeature;

impl Feature for ShiftClickDeleteFeature {
    fn id(&self) -> &'static str {
        "player.shift_click_delete"
    }

    fn name(&self) -> &'static str {
        "Shift+Click Quick Discard"
    }

    fn group(&self) -> FeatureGroup {
        FeatureGroup::Utility
    }

    fn description(&self) -> &'static str {
        "Hold Left Shift + Left Click on an inventory item to discard it without confirmation."
    }

    fn is_enabled(&self, cfg: &AppConfig) -> bool {
        cfg.player.shift_click_delete
    }

    fn set_enabled(&mut self, cfg: &mut AppConfig, enabled: bool) {
        cfg.player.shift_click_delete = enabled;
    }
}

pub struct StreamerModeFeature;

impl Feature for StreamerModeFeature {
    fn id(&self) -> &'static str {
        "player.streamer_mode"
    }

    fn name(&self) -> &'static str {
        "Spoof Streamer Mode"
    }

    fn group(&self) -> FeatureGroup {
        FeatureGroup::Utility
    }

    fn description(&self) -> &'static str {
        "Forces streamer mode on and replaces your visible nickname with <Streamer>."
    }

    fn is_enabled(&self, cfg: &AppConfig) -> bool {
        cfg.player.streamer_mode
    }

    fn set_enabled(&mut self, cfg: &mut AppConfig, enabled: bool) {
        cfg.player.streamer_mode = enabled;
        crate::hooks::player_hooks::apply_streamer_mode(enabled);
    }
}

