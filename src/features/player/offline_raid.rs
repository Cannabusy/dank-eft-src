use crate::core::config::AppConfig;
use crate::features::{Feature, FeatureGroup};

pub struct OfflineRaidFeature;

impl Feature for OfflineRaidFeature {
    fn id(&self) -> &'static str {
        "player.offline_raid_patch"
    }
    fn name(&self) -> &'static str {
        "Offline Raid Patch"
    }
    fn group(&self) -> FeatureGroup {
        FeatureGroup::CoreOffline
    }
    fn description(&self) -> &'static str {
        "Forces local offline game mode for normal raids and map transits (Permanently Active)."
    }
    fn is_always_active(&self) -> bool {
        true
    }
    fn is_enabled(&self, _cfg: &AppConfig) -> bool {
        true
    }
    fn set_enabled(&mut self, cfg: &mut AppConfig, _enabled: bool) {
        cfg.player.offline_raid_patch = true;
    }
}

pub struct SkipProfileSelectFeature;

impl Feature for SkipProfileSelectFeature {
    fn id(&self) -> &'static str {
        "player.skip_profile_select"
    }
    fn name(&self) -> &'static str {
        "Skip Profile Select"
    }
    fn group(&self) -> FeatureGroup {
        FeatureGroup::CoreOffline
    }
    fn description(&self) -> &'static str {
        "Automatically selects the PvE profile slot after profile data loads at startup."
    }
    fn is_enabled(&self, cfg: &AppConfig) -> bool {
        cfg.player.skip_profile_select
    }
    fn set_enabled(&mut self, cfg: &mut AppConfig, enabled: bool) {
        cfg.player.skip_profile_select = enabled;
    }
}

