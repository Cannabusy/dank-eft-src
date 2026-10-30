use crate::core::config::{self, AppConfig};
use crate::core::state;
use crate::features::{Feature, FeatureGroup};
use crate::game::camera::get_fps_camera;
use crate::game::functions::{
    component_get_transform, physics_raycast, player_body_update_renders, transform_get_forward,
    transform_get_position, transform_get_right, transform_get_rotation, transform_get_up,
    transform_set_position, transform_set_rotation,
};
use crate::game::world;
use crate::il2cpp::api::{read_obj_field, write_obj_field};
use crate::il2cpp::types::{Quaternion, RaycastHit, Vector3};
use crate::memory::ptr::{is_unity_object_alive, is_valid_address};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use windows::Win32::System::SystemInformation::GetTickCount64;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_RBUTTON};

static WAS_ACTIVE: AtomicBool = AtomicBool::new(false);
static IN_1ST_ADS: AtomicBool = AtomicBool::new(false);
static AIM_LATCH: AtomicBool = AtomicBool::new(false);
static AIM_LATCH_TIME: AtomicU64 = AtomicU64::new(0);
static PREV_RMB: AtomicBool = AtomicBool::new(false);

pub struct ThirdPersonFeature;

impl Feature for ThirdPersonFeature {
    fn id(&self) -> &'static str {
        "player.third_person"
    }
    fn name(&self) -> &'static str {
        "3rd Person Cam"
    }
    fn group(&self) -> FeatureGroup {
        FeatureGroup::Camera
    }
    fn description(&self) -> &'static str {
        "Over-the-shoulder 3rd person perspective with automatic 1st person ADS transition and obstacle collision."
    }
    fn is_enabled(&self, cfg: &AppConfig) -> bool {
        cfg.player.third_person
    }
    fn set_enabled(&mut self, cfg: &mut AppConfig, enabled: bool) {
        cfg.player.third_person = enabled;
    }
    fn has_settings_ui(&self) -> bool {
        true
    }

    fn render_settings_ui(&mut self, ui: &mut egui::Ui, cfg: &mut AppConfig) -> bool {
        let mut changed = false;
        ui.horizontal(|ui| {
            ui.label("Camera Distance:");
            changed |= ui
                .add(
                    egui::Slider::new(&mut cfg.player.third_person_distance, 0.5..=6.0)
                        .suffix(" m"),
                )
                .changed();
        });
        ui.horizontal(|ui| {
            ui.label("Shoulder Offset:");
            changed |= ui
                .add(
                    egui::Slider::new(&mut cfg.player.third_person_shoulder, -1.5..=1.5)
                        .suffix(" m"),
                )
                .changed();
        });
        ui.horizontal(|ui| {
            ui.label("Height Offset:");
            changed |= ui
                .add(
                    egui::Slider::new(&mut cfg.player.third_person_height, -0.5..=1.5)
                        .suffix(" m"),
                )
                .changed();
        });
        ui.horizontal(|ui| {
            ui.label("Pitch Offset:");
            changed |= ui
                .add(
                    egui::Slider::new(&mut cfg.player.third_person_pitch, -45.0..=45.0)
                        .suffix(" deg"),
                )
                .changed();
        });
        ui.horizontal(|ui| {
            ui.label("Yaw Offset:");
            changed |= ui
                .add(
                    egui::Slider::new(&mut cfg.player.third_person_yaw, -45.0..=45.0)
                        .suffix(" deg"),
                )
                .changed();
        });
        changed |= ui
            .checkbox(
                &mut cfg.player.third_person_collision,
                "Obstacle Collision Avoidance",
            )
            .changed();
        ui.horizontal(|ui| {
            changed |= ui
                .checkbox(
                    &mut cfg.player.third_person_crosshair,
                    "Dynamic Aim Crosshair",
                )
                .changed();
            if cfg.player.third_person_crosshair {
                changed |= ui
                    .color_edit_button_rgba_unmultiplied(&mut cfg.player.third_person_crosshair_color)
                    .changed();
            }
        });
        if cfg.player.third_person_crosshair {
            ui.horizontal(|ui| {
                ui.label("Crosshair Offset X:");
                changed |= ui
                    .add(
                        egui::Slider::new(
                            &mut cfg.player.third_person_crosshair_offset_x,
                            -500.0..=500.0,
                        )
                        .suffix(" px"),
                    )
                    .changed();
            });
            ui.horizontal(|ui| {
                ui.label("Crosshair Offset Y:");
                changed |= ui
                    .add(
                        egui::Slider::new(
                            &mut cfg.player.third_person_crosshair_offset_y,
                            -500.0..=500.0,
                        )
                        .suffix(" px"),
                    )
                    .changed();
            });
        }
        changed
    }

    fn on_raid_exit(&mut self) {
        reset_state();
    }
}

fn look_rotation(fwd: Vector3, up: Vector3) -> Quaternion {
    let f = fwd.normalized();
    let u = up.normalized();
    let r = Vector3::new(
        u.y * f.z - u.z * f.y,
        u.z * f.x - u.x * f.z,
        u.x * f.y - u.y * f.x,
    )
    .normalized();
    let u2 = Vector3::new(
        f.y * r.z - f.z * r.y,
        f.z * r.x - f.x * r.z,
        f.x * r.y - f.y * r.x,
    );

    let m00 = r.x;
    let m01 = u2.x;
    let m02 = f.x;
    let m10 = r.y;
    let m11 = u2.y;
    let m12 = f.y;
    let m20 = r.z;
    let m21 = u2.z;
    let m22 = f.z;

    let trace = m00 + m11 + m22;
    if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        Quaternion {
            w: 0.25 * s,
            x: (m21 - m12) / s,
            y: (m02 - m20) / s,
            z: (m10 - m01) / s,
        }
    } else if (m00 > m11) && (m00 > m22) {
        let s = (1.0 + m00 - m11 - m22).sqrt() * 2.0;
        Quaternion {
            w: (m21 - m12) / s,
            x: 0.25 * s,
            y: (m01 + m10) / s,
            z: (m02 + m20) / s,
        }
    } else if m11 > m22 {
        let s = (1.0 + m11 - m00 - m22).sqrt() * 2.0;
        Quaternion {
            w: (m02 - m20) / s,
            x: (m01 + m10) / s,
            y: 0.25 * s,
            z: (m12 + m21) / s,
        }
    } else {
        let s = (1.0 + m22 - m00 - m11).sqrt() * 2.0;
        Quaternion {
            w: (m10 - m01) / s,
            x: (m02 + m20) / s,
            y: (m12 + m21) / s,
            z: 0.25 * s,
        }
    }
}

pub fn reset_state() {
    WAS_ACTIVE.store(false, Ordering::Relaxed);
    IN_1ST_ADS.store(false, Ordering::Relaxed);
    AIM_LATCH.store(false, Ordering::Relaxed);
    PREV_RMB.store(false, Ordering::Relaxed);
}

/// Called from PlayerCameraController.LateUpdate hook when 3rd person is toggled off
pub unsafe fn on_disable(camera_controller: usize) {
    if !WAS_ACTIVE.load(Ordering::Relaxed) || !is_valid_address(camera_controller) {
        return;
    }
    WAS_ACTIVE.store(false, Ordering::Relaxed);
    IN_1ST_ADS.store(false, Ordering::Relaxed);
    AIM_LATCH.store(false, Ordering::Relaxed);

    write_obj_field(camera_controller, "ExternalControl", false);
    if let Some(player) = read_obj_field::<usize>(camera_controller, "<Player>k__BackingField") {
        if let Some(player_body) = read_obj_field::<usize>(player, "_playerBody") {
            if is_valid_address(player_body) {
                let side = read_obj_field::<i32>(player_body, "_side").unwrap_or(0);
                player_body_update_renders(player_body, 0 /* FirstPerson */, side);
            }
        }
    }
}

/// Called from PlayerCameraController.LateUpdate hook
pub unsafe fn update_from_late_update(camera_controller: usize) {
    if !is_valid_address(camera_controller) || !world::is_in_game() {
        WAS_ACTIVE.store(false, Ordering::Relaxed);
        return;
    }

    if !config::read(|c| c.player.third_person) {
        on_disable(camera_controller);
        return;
    }

    let Some(my_player) = world::local_player() else {
        return;
    };
    let Some(player) = read_obj_field::<usize>(camera_controller, "<Player>k__BackingField") else {
        return;
    };
    if player != my_player {
        return;
    }

    let Some(player_body) = read_obj_field::<usize>(player, "_playerBody") else {
        return;
    };
    let Some(fps_state) = read_obj_field::<usize>(camera_controller, "_currentCameraState") else {
        return;
    };
    if !is_unity_object_alive(player_body) || !is_valid_address(fps_state) {
        return;
    }

    let menu_open = state::is_menu_open();
    let raw_rmb = (GetAsyncKeyState(VK_RBUTTON.0 as i32) as u16 & 0x8000) != 0;
    let rmb_down = !menu_open && raw_rmb;
    let prev_rmb = PREV_RMB.swap(raw_rmb, Ordering::Relaxed);
    let rmb_just_pressed = rmb_down && !prev_rmb;

    let in_inv = read_obj_field::<bool>(player, "_isInventoryOpened").unwrap_or(false);
    let mut is_native_aiming = false;
    let mut is_sprinting = false;

    if read_obj_field::<usize>(player, "_handsController").unwrap_or(0) != 0 {
        if let Some(pwa) =
            read_obj_field::<usize>(player, "<ProceduralWeaponAnimation>k__BackingField")
        {
            if is_valid_address(pwa) {
                is_native_aiming = read_obj_field::<bool>(pwa, "_isAiming").unwrap_or(false);
                is_sprinting = read_obj_field::<bool>(pwa, "_sprinting").unwrap_or(false);
            }
        }
    }

    if is_sprinting || in_inv || menu_open {
        IN_1ST_ADS.store(false, Ordering::Relaxed);
        AIM_LATCH.store(false, Ordering::Relaxed);
    }

    let now = GetTickCount64();
    if !menu_open {
        if !IN_1ST_ADS.load(Ordering::Relaxed) {
            if rmb_just_pressed && !in_inv && !is_sprinting {
                AIM_LATCH.store(true, Ordering::Relaxed);
                AIM_LATCH_TIME.store(now, Ordering::Relaxed);
            }
            if AIM_LATCH.load(Ordering::Relaxed) {
                if is_native_aiming {
                    IN_1ST_ADS.store(true, Ordering::Relaxed);
                    AIM_LATCH.store(false, Ordering::Relaxed);
                } else if now.saturating_sub(AIM_LATCH_TIME.load(Ordering::Relaxed)) > 450 {
                    AIM_LATCH.store(false, Ordering::Relaxed);
                }
            }
        } else if !is_native_aiming && !rmb_down {
            IN_1ST_ADS.store(false, Ordering::Relaxed);
            AIM_LATCH.store(false, Ordering::Relaxed);
        }
    }

    let should_switch_to_1st = !menu_open
        && (IN_1ST_ADS.load(Ordering::Relaxed)
            || AIM_LATCH.load(Ordering::Relaxed)
            || (rmb_down && !in_inv));

    if should_switch_to_1st {
        write_obj_field(camera_controller, "ExternalControl", false);
        if WAS_ACTIVE.swap(false, Ordering::Relaxed) {
            let side = read_obj_field::<i32>(player_body, "_side").unwrap_or(0);
            player_body_update_renders(player_body, 0 /* FirstPerson */, side);
        }
        return;
    }

    if !WAS_ACTIVE.swap(true, Ordering::Relaxed) {
        let side = read_obj_field::<i32>(player_body, "_side").unwrap_or(0);
        player_body_update_renders(player_body, 1 /* ThirdPerson */, side);
    }

    write_obj_field(camera_controller, "ExternalControl", true);

    let mut cam_tr = read_obj_field::<usize>(fps_state, "_cameraTransform").unwrap_or(0);
    let mut head_tr = read_obj_field::<usize>(fps_state, "_playerCameraTransform").unwrap_or(0);

    if !is_valid_address(head_tr) {
        head_tr = read_obj_field::<usize>(player, "<CameraPosition>k__BackingField").unwrap_or(0);
    }
    if !is_valid_address(cam_tr) {
        let fps_cam = get_fps_camera();
        if fps_cam != 0 {
            cam_tr = component_get_transform(fps_cam);
        }
    }
    if !is_valid_address(cam_tr) || !is_valid_address(head_tr) {
        return;
    }

    let (Some(head_pos), Some(forward), Some(right), Some(up)) = (
        transform_get_position(head_tr),
        transform_get_forward(head_tr),
        transform_get_right(head_tr),
        transform_get_up(head_tr),
    ) else {
        return;
    };
    let head_rot = transform_get_rotation(head_tr).unwrap_or_else(Quaternion::identity);

    let (distance_back, shoulder_right, elevation_up, pitch_off, yaw_off, collision_on) =
        config::read(|c| {
            (
                c.player.third_person_distance.max(0.20),
                c.player.third_person_shoulder,
                c.player.third_person_height,
                c.player.third_person_pitch,
                c.player.third_person_yaw,
                c.player.third_person_collision,
            )
        });

    let offset = Vector3::new(
        (-forward.x * distance_back) + (right.x * shoulder_right) + (up.x * elevation_up),
        (-forward.y * distance_back) + (right.y * shoulder_right) + (up.y * elevation_up),
        (-forward.z * distance_back) + (right.z * shoulder_right) + (up.z * elevation_up),
    );

    let mut target_pos = Vector3::new(
        head_pos.x + offset.x,
        head_pos.y + offset.y,
        head_pos.z + offset.z,
    );

    if collision_on {
        let total_dist = offset.length();
        if total_dist > 0.40 {
            let dir = Vector3::new(
                offset.x / total_dist,
                offset.y / total_dist,
                offset.z / total_dist,
            );
            let ray_start = Vector3::new(
                head_pos.x + dir.x * 0.35,
                head_pos.y + dir.y * 0.35,
                head_pos.z + dir.z * 0.35,
            );
            let check_dist = total_dist - 0.35;
            let mut hit = RaycastHit::default();
            const OBSTACLE_MASK: i32 = (1 << 0) | (1 << 15) | (1 << 16) | (1 << 22);
            if physics_raycast(ray_start, dir, &mut hit, check_dist, OBSTACLE_MASK) {
                if hit.distance > 0.01 && hit.distance < check_dist {
                    let safe_dist = (hit.distance + 0.35 - 0.18).max(0.20);
                    target_pos = Vector3::new(
                        head_pos.x + dir.x * safe_dist,
                        head_pos.y + dir.y * safe_dist,
                        head_pos.z + dir.z * safe_dist,
                    );
                }
            }
        }
    }

    transform_set_position(cam_tr, target_pos);

    // 3D Camera Convergence: align camera rotation with player head aim point
    let mut final_rot = head_rot;
    let aim_ray_start = Vector3::new(
        head_pos.x + forward.x * 0.45,
        head_pos.y + forward.y * 0.45,
        head_pos.z + forward.z * 0.45,
    );
    let mut aim_point = Vector3::new(
        head_pos.x + forward.x * 100.0,
        head_pos.y + forward.y * 100.0,
        head_pos.z + forward.z * 100.0,
    );
    let mut aim_hit = RaycastHit::default();
    const AIM_MASK: i32 = (1 << 0) | (1 << 15) | (1 << 16) | (1 << 22);
    if physics_raycast(aim_ray_start, forward, &mut aim_hit, 100.0, AIM_MASK) {
        if aim_hit.distance > 1.2 {
            aim_point = aim_hit.point;
        } else {
            let safe_d = (aim_hit.distance + 0.45).max(1.5);
            aim_point = Vector3::new(
                head_pos.x + forward.x * safe_d,
                head_pos.y + forward.y * safe_d,
                head_pos.z + forward.z * safe_d,
            );
        }
    }
    let look_dir = Vector3::new(
        aim_point.x - target_pos.x,
        aim_point.y - target_pos.y,
        aim_point.z - target_pos.z,
    );
    if look_dir.length() > 0.1 {
        final_rot = look_rotation(look_dir, Vector3::new(0.0, 1.0, 0.0));
    }

    if pitch_off != 0.0 || yaw_off != 0.0 {
        let user_rot = Quaternion::from_euler_deg(pitch_off, yaw_off, 0.0);
        final_rot = final_rot.mul(&user_rot);
    }
    transform_set_rotation(cam_tr, final_rot);
}

/// Renders the 3rd-person aim crosshair onto the egui foreground painter
pub fn render_crosshair_overlay(ctx: &egui::Context) {
    if state::is_menu_open()
        || !WAS_ACTIVE.load(Ordering::Relaxed)
        || IN_1ST_ADS.load(Ordering::Relaxed)
        || AIM_LATCH.load(Ordering::Relaxed)
        || !world::is_in_game()
    {
        return;
    }

    let (enabled, crosshair_on, color_rgba, off_x, off_y) = config::read(|c| {
        (
            c.player.third_person,
            c.player.third_person_crosshair,
            c.player.third_person_crosshair_color,
            c.player.third_person_crosshair_offset_x,
            c.player.third_person_crosshair_offset_y,
        )
    });
    if !enabled || !crosshair_on {
        return;
    }

    let rect = ctx.screen_rect();
    let center = egui::pos2(rect.width() * 0.5 + off_x, rect.height() * 0.5 + off_y);
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("tp_crosshair"),
    ));
    let col = egui::Color32::from_rgba_unmultiplied(
        (color_rgba[0] * 255.0) as u8,
        (color_rgba[1] * 255.0) as u8,
        (color_rgba[2] * 255.0) as u8,
        (color_rgba[3] * 255.0) as u8,
    );
    let shadow = egui::Color32::from_black_alpha(180);

    let gap = 4.0;
    let len = 9.0;
    for (stroke_col, width) in [(shadow, 3.0_f32), (col, 1.5_f32)] {
        let stroke = egui::Stroke::new(width, stroke_col);
        painter.line_segment(
            [
                egui::pos2(center.x - gap - len, center.y),
                egui::pos2(center.x - gap, center.y),
            ],
            stroke,
        );
        painter.line_segment(
            [
                egui::pos2(center.x + gap, center.y),
                egui::pos2(center.x + gap + len, center.y),
            ],
            stroke,
        );
        painter.line_segment(
            [
                egui::pos2(center.x, center.y - gap - len),
                egui::pos2(center.x, center.y - gap),
            ],
            stroke,
        );
        painter.line_segment(
            [
                egui::pos2(center.x, center.y + gap),
                egui::pos2(center.x, center.y + gap + len),
            ],
            stroke,
        );
    }
    painter.circle_filled(center, 1.5, col);
}

