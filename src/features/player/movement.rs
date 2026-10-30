use crate::core::config::AppConfig;
use crate::core::state;
use crate::features::{Feature, FeatureGroup};
use crate::game::functions::{
    player_get_bifacial_transform, transform_get_forward, transform_get_position,
    transform_get_right, transform_get_up, transform_set_position,
};
use crate::il2cpp::api::{read_obj_field, write_obj_field};
use crate::memory::ptr::is_valid_address;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VK_LCONTROL, VK_SPACE,
};
use windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow;

pub struct MovementSpeedFeature {
    cached: bool,
    was_active: bool,
    last_player: usize,

    orig_state_speed_limit: f32,
    orig_state_sprint_speed_limit: f32,
    orig_sprinting_speed: f32,
    orig_sprinting_perk_mult: f32,
    orig_max_speed: f32,
    orig_walk_inertia: f32,
    orig_sprint_brake_inertia: f32,
    orig_accel_range: f32,

    orig_phys_sprint_accel: f32,
    orig_phys_presprint_accel: f32,
    orig_phys_walk_speed_limit: f32,
    orig_phys_inertia: f32,
    orig_phys_side_inertia: f32,
    orig_phys_diag_inertia: f32,

    orig_pcc_speed_limit: f32,
}

impl Default for MovementSpeedFeature {
    fn default() -> Self {
        Self {
            cached: false,
            was_active: false,
            last_player: 0,
            orig_state_speed_limit: 5.0,
            orig_state_sprint_speed_limit: 7.5,
            orig_sprinting_speed: 7.5,
            orig_sprinting_perk_mult: 1.0,
            orig_max_speed: 5.6,
            orig_walk_inertia: 1.0,
            orig_sprint_brake_inertia: 1.0,
            orig_accel_range: 1.0,
            orig_phys_sprint_accel: 1.0,
            orig_phys_presprint_accel: 1.0,
            orig_phys_walk_speed_limit: 5.0,
            orig_phys_inertia: 1.0,
            orig_phys_side_inertia: 1.0,
            orig_phys_diag_inertia: 1.0,
            orig_pcc_speed_limit: 10.0,
        }
    }
}

impl Feature for MovementSpeedFeature {
    fn id(&self) -> &'static str {
        "player.movement_speed"
    }
    fn name(&self) -> &'static str {
        "Movement Speed"
    }
    fn group(&self) -> FeatureGroup {
        FeatureGroup::Movement
    }
    fn description(&self) -> &'static str {
        "Scale native sprint speed, movement acceleration, and optionally remove movement inertia."
    }
    fn is_enabled(&self, cfg: &AppConfig) -> bool {
        cfg.player.speed_hack
    }
    fn set_enabled(&mut self, cfg: &mut AppConfig, enabled: bool) {
        cfg.player.speed_hack = enabled;
    }
    fn has_settings_ui(&self) -> bool {
        true
    }

    fn render_settings_ui(&mut self, ui: &mut egui::Ui, cfg: &mut AppConfig) -> bool {
        let mut changed = false;
        ui.horizontal(|ui| {
            ui.label("Sprint Multiplier:");
            changed |= ui
                .add(
                    egui::Slider::new(&mut cfg.player.sprint_multiplier, 1.0..=5.0)
                        .suffix("x")
                        .step_by(0.1),
                )
                .changed();
        });
        ui.horizontal(|ui| {
            ui.label("Acceleration:");
            changed |= ui
                .add(
                    egui::Slider::new(&mut cfg.player.acceleration_multiplier, 1.0..=5.0)
                        .suffix("x")
                        .step_by(0.1),
                )
                .changed();
        });
        changed |= ui
            .checkbox(&mut cfg.player.no_inertia, "No Movement Inertia")
            .changed();
        changed
    }

    fn on_tick(&mut self, local_player: usize, cfg: &AppConfig) {
        unsafe {
            let Some(movement_ctx) =
                read_obj_field::<usize>(local_player, "<MovementContext>k__BackingField")
            else {
                return;
            };
            if !is_valid_address(movement_ctx) {
                return;
            }

            let physical = read_obj_field::<usize>(local_player, "Physical").unwrap_or(0);
            let pcc = read_obj_field::<usize>(local_player, "_characterController").unwrap_or(0);

            if cfg.player.speed_hack {
                if !self.cached || self.last_player != local_player {
                    let sl = read_obj_field::<f32>(movement_ctx, "<StateSpeedLimit>k__BackingField")
                        .unwrap_or(5.0);
                    self.orig_state_speed_limit = if sl >= 3.0 { sl } else { 5.0 };

                    let ssl = read_obj_field::<f32>(
                        movement_ctx,
                        "<StateSprintSpeedLimit>k__BackingField",
                    )
                    .unwrap_or(7.5);
                    self.orig_state_sprint_speed_limit = if ssl >= 4.0 { ssl } else { 7.5 };

                    let ss = read_obj_field::<f32>(movement_ctx, "<SprintingSpeed>k__BackingField")
                        .unwrap_or(7.5);
                    self.orig_sprinting_speed = if ss >= 4.0 { ss } else { 7.5 };

                    let spm = read_obj_field::<f32>(
                        movement_ctx,
                        "<SprintingSpeedPerkMultiplier>k__BackingField",
                    )
                    .unwrap_or(1.0);
                    self.orig_sprinting_perk_mult = if spm > 0.05 { spm } else { 1.0 };

                    let ms = read_obj_field::<f32>(movement_ctx, "<MaxSpeed>k__BackingField")
                        .unwrap_or(5.6);
                    self.orig_max_speed = if ms > 1.0 { ms } else { 5.6 };

                    let wi = read_obj_field::<f32>(movement_ctx, "<WalkInertia>k__BackingField")
                        .unwrap_or(1.0);
                    self.orig_walk_inertia = if wi > 0.0 { wi } else { 1.0 };

                    let sbi = read_obj_field::<f32>(
                        movement_ctx,
                        "<SprintBrakeInertia>k__BackingField",
                    )
                    .unwrap_or(1.0);
                    self.orig_sprint_brake_inertia = if sbi > 0.0 { sbi } else { 1.0 };

                    let ar = read_obj_field::<f32>(
                        movement_ctx,
                        "<CachedMovementAccelerationRange>k__BackingField",
                    )
                    .unwrap_or(1.0);
                    self.orig_accel_range = if ar > 0.05 { ar } else { 1.0 };

                    if is_valid_address(physical) {
                        let sa =
                            read_obj_field::<f32>(physical, "SprintAcceleration").unwrap_or(1.0);
                        self.orig_phys_sprint_accel = if sa > 0.05 { sa } else { 1.0 };

                        let psa = read_obj_field::<f32>(physical, "PreSprintAcceleration")
                            .unwrap_or(1.0);
                        self.orig_phys_presprint_accel = if psa > 0.05 { psa } else { 1.0 };

                        let wsl =
                            read_obj_field::<f32>(physical, "WalkSpeedLimit").unwrap_or(5.0);
                        self.orig_phys_walk_speed_limit = if wsl > 1.0 { wsl } else { 5.0 };

                        let ine = read_obj_field::<f32>(physical, "Inertia").unwrap_or(1.0);
                        self.orig_phys_inertia = if ine > 0.0 { ine } else { 1.0 };

                        let msi =
                            read_obj_field::<f32>(physical, "MoveSideInertia").unwrap_or(1.0);
                        self.orig_phys_side_inertia = if msi > 0.0 { msi } else { 1.0 };

                        let mdi = read_obj_field::<f32>(physical, "MoveDiagonalInertia")
                            .unwrap_or(1.0);
                        self.orig_phys_diag_inertia = if mdi > 0.0 { mdi } else { 1.0 };
                    }

                    if is_valid_address(pcc) {
                        let psl =
                            read_obj_field::<f32>(pcc, "<SpeedLimit>k__BackingField").unwrap_or(10.0);
                        if psl > 1.0 {
                            self.orig_pcc_speed_limit = psl;
                        }
                    }

                    self.cached = true;
                    self.last_player = local_player;
                }

                let sprint_mult = cfg.player.sprint_multiplier.max(1.0);
                let accel_mult = cfg.player.acceleration_multiplier.max(1.0);
                let target_sprint = self.orig_state_sprint_speed_limit * sprint_mult;

                write_obj_field(
                    movement_ctx,
                    "<StateSprintSpeedLimit>k__BackingField",
                    target_sprint,
                );
                write_obj_field(
                    movement_ctx,
                    "<SprintingSpeed>k__BackingField",
                    self.orig_sprinting_speed * sprint_mult,
                );
                write_obj_field(
                    movement_ctx,
                    "<SprintingSpeedPerkMultiplier>k__BackingField",
                    self.orig_sprinting_perk_mult * sprint_mult,
                );
                if read_obj_field::<f32>(movement_ctx, "_sprintSpeed").unwrap_or(0.0) > 0.0 {
                    write_obj_field(movement_ctx, "_sprintSpeed", target_sprint);
                }
                write_obj_field(
                    movement_ctx,
                    "<StateSpeedLimit>k__BackingField",
                    target_sprint,
                );
                write_obj_field(
                    movement_ctx,
                    "<MaxSpeed>k__BackingField",
                    self.orig_max_speed * sprint_mult,
                );

                if is_valid_address(pcc) {
                    write_obj_field(
                        pcc,
                        "<SpeedLimit>k__BackingField",
                        self.orig_pcc_speed_limit * sprint_mult,
                    );
                }

                if let Some(limiter) = read_obj_field::<usize>(movement_ctx, "_speedLimiter") {
                    if is_valid_address(limiter)
                        && read_obj_field::<f32>(limiter, "_speed").unwrap_or(0.0) > 0.0
                    {
                        write_obj_field(limiter, "_speed", target_sprint);
                    }
                }

                write_obj_field(
                    movement_ctx,
                    "<CachedMovementAccelerationRange>k__BackingField",
                    self.orig_accel_range * accel_mult,
                );

                if cfg.player.no_inertia {
                    write_obj_field(movement_ctx, "<WalkInertia>k__BackingField", 0.0f32);
                    write_obj_field(movement_ctx, "<SprintBrakeInertia>k__BackingField", 0.0f32);
                } else if accel_mult > 1.0 {
                    write_obj_field(
                        movement_ctx,
                        "<WalkInertia>k__BackingField",
                        self.orig_walk_inertia / accel_mult,
                    );
                    write_obj_field(
                        movement_ctx,
                        "<SprintBrakeInertia>k__BackingField",
                        self.orig_sprint_brake_inertia / accel_mult,
                    );
                }

                if is_valid_address(physical) {
                    write_obj_field(
                        physical,
                        "WalkSpeedLimit",
                        self.orig_phys_walk_speed_limit * sprint_mult,
                    );
                    write_obj_field(
                        physical,
                        "SprintAcceleration",
                        self.orig_phys_sprint_accel * accel_mult,
                    );
                    write_obj_field(
                        physical,
                        "PreSprintAcceleration",
                        self.orig_phys_presprint_accel * accel_mult,
                    );

                    if cfg.player.no_inertia {
                        write_obj_field(physical, "Inertia", 0.0f32);
                        write_obj_field(physical, "MoveSideInertia", 0.0f32);
                        write_obj_field(physical, "MoveDiagonalInertia", 0.0f32);
                    } else if accel_mult > 1.0 {
                        write_obj_field(
                            physical,
                            "Inertia",
                            self.orig_phys_inertia / accel_mult,
                        );
                        write_obj_field(
                            physical,
                            "MoveSideInertia",
                            self.orig_phys_side_inertia / accel_mult,
                        );
                        write_obj_field(
                            physical,
                            "MoveDiagonalInertia",
                            self.orig_phys_diag_inertia / accel_mult,
                        );
                    }
                }

                self.was_active = true;
            } else if self.was_active {
                if self.cached {
                    write_obj_field(
                        movement_ctx,
                        "<StateSpeedLimit>k__BackingField",
                        self.orig_state_speed_limit,
                    );
                    write_obj_field(
                        movement_ctx,
                        "<StateSprintSpeedLimit>k__BackingField",
                        self.orig_state_sprint_speed_limit,
                    );
                    write_obj_field(
                        movement_ctx,
                        "<SprintingSpeed>k__BackingField",
                        self.orig_sprinting_speed,
                    );
                    write_obj_field(
                        movement_ctx,
                        "<SprintingSpeedPerkMultiplier>k__BackingField",
                        self.orig_sprinting_perk_mult,
                    );
                    write_obj_field(
                        movement_ctx,
                        "<MaxSpeed>k__BackingField",
                        self.orig_max_speed,
                    );
                    write_obj_field(
                        movement_ctx,
                        "<WalkInertia>k__BackingField",
                        self.orig_walk_inertia,
                    );
                    write_obj_field(
                        movement_ctx,
                        "<SprintBrakeInertia>k__BackingField",
                        self.orig_sprint_brake_inertia,
                    );
                    write_obj_field(
                        movement_ctx,
                        "<CachedMovementAccelerationRange>k__BackingField",
                        self.orig_accel_range,
                    );

                    if is_valid_address(physical) {
                        write_obj_field(
                            physical,
                            "WalkSpeedLimit",
                            self.orig_phys_walk_speed_limit,
                        );
                        write_obj_field(
                            physical,
                            "SprintAcceleration",
                            self.orig_phys_sprint_accel,
                        );
                        write_obj_field(
                            physical,
                            "PreSprintAcceleration",
                            self.orig_phys_presprint_accel,
                        );
                        write_obj_field(physical, "Inertia", self.orig_phys_inertia);
                        write_obj_field(physical, "MoveSideInertia", self.orig_phys_side_inertia);
                        write_obj_field(
                            physical,
                            "MoveDiagonalInertia",
                            self.orig_phys_diag_inertia,
                        );
                    }
                    if is_valid_address(pcc) {
                        write_obj_field(
                            pcc,
                            "<SpeedLimit>k__BackingField",
                            self.orig_pcc_speed_limit,
                        );
                    }
                }
                self.was_active = false;
            }
        }
    }

    fn on_raid_exit(&mut self) {
        self.cached = false;
        self.was_active = false;
        self.last_player = 0;
    }
}

fn is_game_window_focused() -> bool {
    let game_hwnd = state::GAME_WINDOW_HWND.load(std::sync::atomic::Ordering::Relaxed);
    if game_hwnd == 0 {
        return true;
    }
    unsafe {
        let fg = GetForegroundWindow();
        fg.0.is_null() || (fg.0 as usize) == game_hwnd
    }
}

#[derive(Default)]
pub struct FlyModeFeature {
    was_descending: bool,
}

impl Feature for FlyModeFeature {
    fn id(&self) -> &'static str {
        "player.fly_mode"
    }
    fn name(&self) -> &'static str {
        "Fly Mode"
    }
    fn group(&self) -> FeatureGroup {
        FeatureGroup::Movement
    }
    fn description(&self) -> &'static str {
        "Vertical flight control in raid (Hold Space to ascend, Left Ctrl to descend, release to hover)."
    }
    fn is_enabled(&self, cfg: &AppConfig) -> bool {
        cfg.player.fly_mode
    }
    fn set_enabled(&mut self, cfg: &mut AppConfig, enabled: bool) {
        cfg.player.fly_mode = enabled;
    }
    fn has_settings_ui(&self) -> bool {
        true
    }

    fn render_settings_ui(&mut self, ui: &mut egui::Ui, cfg: &mut AppConfig) -> bool {
        ui.horizontal(|ui| {
            ui.label("Fly Speed:");
            ui.add(egui::Slider::new(&mut cfg.player.fly_speed, 1.0..=50.0).step_by(0.5))
                .changed()
        })
        .inner
    }

    fn on_tick(&mut self, local_player: usize, cfg: &AppConfig) {
        if !cfg.player.fly_mode || state::is_menu_open() || !is_game_window_focused() {
            self.was_descending = false;
            return;
        }

        unsafe {
            let bft = player_get_bifacial_transform(local_player);
            if !is_valid_address(bft) {
                return;
            }
            let Some(transform) = read_obj_field::<usize>(bft, "Original") else {
                return;
            };
            let Some(movement_ctx) =
                read_obj_field::<usize>(local_player, "<MovementContext>k__BackingField")
            else {
                return;
            };
            if !is_valid_address(transform) || !is_valid_address(movement_ctx) {
                return;
            }

            let Some(up) = transform_get_up(transform) else {
                return;
            };
            let Some(mut pos) = transform_get_position(transform) else {
                return;
            };

            let step = 0.2 * cfg.player.fly_speed;
            let mut dx = 0.0f32;
            let mut dy = 0.0f32;
            let mut dz = 0.0f32;

            let space_held = (GetAsyncKeyState(VK_SPACE.0 as i32) as u16 & 0x8000) != 0;
            let ctrl_held = (GetAsyncKeyState(VK_LCONTROL.0 as i32) as u16 & 0x8000) != 0;

            if space_held {
                write_obj_field(movement_ctx, "FreefallTime", -0.4f32);
                dx += up.x * step;
                dy += up.y * step;
                dz += up.z * step;
            } else if ctrl_held {
                write_obj_field(movement_ctx, "FreefallTime", 0.0f32);
                dx -= up.x * step;
                dy -= up.y * step;
                dz -= up.z * step;
                self.was_descending = true;
            } else {
                write_obj_field(movement_ctx, "FreefallTime", 0.0f32);
                self.was_descending = false;
            }

            write_obj_field(movement_ctx, "_isGrounded", true);
            write_obj_field(movement_ctx, "<FallHeight>k__BackingField", 0.0f32);
            write_obj_field(movement_ctx, "_startFallingHeight", pos.y);
            write_obj_field(movement_ctx, "_startFlyHeight", pos.y);

            if let Some(vert_speed) = read_obj_field::<usize>(movement_ctx, "VerticalSpeed") {
                if is_valid_address(vert_speed) {
                    write_obj_field(vert_speed, "cachedAvarage", 0.0f32);
                }
            }

            if dx != 0.0 || dy != 0.0 || dz != 0.0 {
                pos.x += dx;
                pos.y += dy;
                pos.z += dz;
                transform_set_position(transform, pos);
            }
        }
    }

    fn on_raid_exit(&mut self) {
        self.was_descending = false;
    }
}

pub struct PhaseModeFeature;

impl Feature for PhaseModeFeature {
    fn id(&self) -> &'static str {
        "player.phase_mode"
    }
    fn name(&self) -> &'static str {
        "Phase Mode"
    }
    fn group(&self) -> FeatureGroup {
        FeatureGroup::Movement
    }
    fn description(&self) -> &'static str {
        "Phase through solid walls, doors, and terrain using WASD movement keys."
    }
    fn is_enabled(&self, cfg: &AppConfig) -> bool {
        cfg.player.phase_mode
    }
    fn set_enabled(&mut self, cfg: &mut AppConfig, enabled: bool) {
        cfg.player.phase_mode = enabled;
    }
    fn has_settings_ui(&self) -> bool {
        true
    }

    fn render_settings_ui(&mut self, ui: &mut egui::Ui, cfg: &mut AppConfig) -> bool {
        ui.horizontal(|ui| {
            ui.label("Phase Speed:");
            ui.add(egui::Slider::new(&mut cfg.player.phase_speed, 1.0..=50.0).step_by(0.5))
                .changed()
        })
        .inner
    }

    fn on_tick(&mut self, local_player: usize, cfg: &AppConfig) {
        if !cfg.player.phase_mode || state::is_menu_open() || !is_game_window_focused() {
            return;
        }

        unsafe {
            let bft = player_get_bifacial_transform(local_player);
            if !is_valid_address(bft) {
                return;
            }
            let Some(transform) = read_obj_field::<usize>(bft, "Original") else {
                return;
            };
            if !is_valid_address(transform) {
                return;
            }

            let Some(forward) = transform_get_forward(transform) else {
                return;
            };
            let Some(right) = transform_get_right(transform) else {
                return;
            };
            let Some(mut pos) = transform_get_position(transform) else {
                return;
            };

            let step = 0.2 * cfg.player.phase_speed;
            let mut dx = 0.0f32;
            let mut dy = 0.0f32;
            let mut dz = 0.0f32;

            if (GetAsyncKeyState(b'W' as i32) as u16 & 0x8000) != 0 {
                dx += forward.x * step;
                dy += forward.y * step;
                dz += forward.z * step;
            }
            if (GetAsyncKeyState(b'S' as i32) as u16 & 0x8000) != 0 {
                dx -= forward.x * step;
                dy -= forward.y * step;
                dz -= forward.z * step;
            }
            if (GetAsyncKeyState(b'A' as i32) as u16 & 0x8000) != 0 {
                dx -= right.x * step;
                dy -= right.y * step;
                dz -= right.z * step;
            }
            if (GetAsyncKeyState(b'D' as i32) as u16 & 0x8000) != 0 {
                dx += right.x * step;
                dy += right.y * step;
                dz += right.z * step;
            }

            if dx == 0.0 && dy == 0.0 && dz == 0.0 {
                return;
            }

            if dx != 0.0 && dz != 0.0 {
                let len = (dx * dx + dz * dz).sqrt();
                if len > 0.0 {
                    dx = (dx / len) * step;
                    dz = (dz / len) * step;
                }
            }

            pos.x += dx;
            pos.y += dy;
            pos.z += dz;
            transform_set_position(transform, pos);
        }
    }
}

