//! Centralized EFT IL2CPP Schema & Fallback Candidates.
//!
//! Why this file exists:
//! When BSG ships an EFT update, field or method names occasionally shift between
//! auto-property backing fields (`<Profile>k__BackingField`), camelCase (`_raidMode`),
//! or PascalCase (`_RaidMode`). By keeping candidate slices in one place and resolving
//! them dynamically through `il2cpp::api::read_obj_field_any` / `resolve_method_any`,
//! maintaining the mod across patches requires zero hunting through feature files.

pub mod player_fields {
    pub const GAME_WORLD: &[&str] = &["<GameWorld>k__BackingField", "GameWorld", "_gameWorld"];
    pub const PROFILE: &[&str] = &["<Profile>k__BackingField", "Profile", "_profile"];
    pub const PHYSICAL: &[&str] = &["<Physical>k__BackingField", "Physical", "_physical"];
    pub const MOVEMENT_CTX: &[&str] = &[
        "<MovementContext>k__BackingField",
        "MovementContext",
        "_movementContext",
    ];
    pub const AI_DATA: &[&str] = &["<AIData>k__BackingField", "AIData", "_aiData"];
    pub const IS_AI: &[&str] = &["<IsAI>k__BackingField", "IsAI", "_isAI"];
    pub const CORPSE: &[&str] = &["Corpse", "_corpse"];
    pub const DESTROYED: &[&str] = &["Destroyed", "_destroyed"];
}

pub mod raid_settings_fields {
    pub const IS_PVE_OFFLINE: &[&str] = &["IsPveOffline", "_isPveOffline"];
    pub const RAID_MODE: &[&str] = &["_raidMode", "_RaidMode", "RaidMode"];
    pub const SELECTED_LOCATION: &[&str] = &["_selectedLocation", "SelectedLocation"];
}

