pub mod d3d11_backend;
pub mod theme;
pub mod win32_input;

use crate::core::{config, diagnostics, keybinds, state};
use crate::features::player::third_person;
use crate::features::{self, FeatureGroup, FeatureTab};
use crate::game::world;
use d3d11_backend::EguiDx11Renderer;
use egui::{
    Align, Align2, Color32, Context, FontFamily, FontId, Frame, Id, Layout, Margin, Order, Pos2,
    Rect, RichText, Rounding, ScrollArea, Sense, Stroke, UiBuilder, Vec2,
};
use once_cell::sync::Lazy;
use parking_lot::Mutex;
use std::collections::HashSet;
use std::time::Instant;
use theme::{
    apply_strain_theme, dank_pill_button, dank_switch, install_fonts, paint_cannabis_leaf,
    palette_by_id, with_alpha, StrainPalette, ALL_STRAINS,
};
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Direct3D11::{
    ID3D11Device, ID3D11DeviceContext, ID3D11RenderTargetView,
};

struct UiController {
    ctx: Context,
    renderer: Option<EguiDx11Renderer>,
    applied_strain: String,
    active_tab: FeatureTab,
    search_query: String,
    favorites_only: bool,
    expanded_settings: HashSet<&'static str>,
    start_instant: Instant,
}

static UI_CONTROLLER: Lazy<Mutex<UiController>> = Lazy::new(|| {
    let ctx = Context::default();
    install_fonts(&ctx);
    Mutex::new(UiController {
        ctx,
        renderer: None,
        applied_strain: String::new(),
        active_tab: FeatureTab::Player,
        search_query: String::new(),
        favorites_only: false,
        expanded_settings: HashSet::new(),
        start_instant: Instant::now(),
    })
});

pub fn init_d3d11(device: &ID3D11Device) {
    let mut ui = UI_CONTROLLER.lock();
    if ui.renderer.is_none() {
        unsafe {
            ui.renderer = EguiDx11Renderer::new(device);
        }
    }
}

pub fn render_frame(
    device: &ID3D11Device,
    ctx_d3d: &ID3D11DeviceContext,
    rtv: &ID3D11RenderTargetView,
    hwnd: HWND,
) {
    let mut ui = UI_CONTROLLER.lock();
    let strain_id = config::read(|cfg| cfg.strain_theme.clone());
    let palette = palette_by_id(&strain_id);

    if ui.applied_strain != palette.id {
        apply_strain_theme(&ui.ctx, &palette);
        ui.applied_strain = palette.id.to_string();
    }

    let (raw_input, screen_size) = win32_input::take_raw_input(hwnd);
    let egui_ctx = ui.ctx.clone();
    let elapsed_secs = ui.start_instant.elapsed().as_secs_f32();

    let full_output = egui_ctx.run(raw_input, |ctx| {
        // 1. Render live ESP & Aimbot overlays on background layer
        crate::features::visuals::render_esp_overlay(ctx);
        crate::features::combat::render_aimbot_overlay(ctx);

        // 2. Render 3rd person dynamic raycast crosshair when active
        third_person::render_crosshair_overlay(ctx);

        // 3. Render DankLoader-styled top-left pill watermark
        render_watermark(ctx, &palette, elapsed_secs);

        // 4. Render main DankLoader-styled window shell if open
        if state::is_menu_open() {
            let ui_ref = &mut *ui;
            render_main_window(
                ctx,
                &palette,
                elapsed_secs,
                &mut ui_ref.active_tab,
                &mut ui_ref.search_query,
                &mut ui_ref.favorites_only,
                &mut ui_ref.expanded_settings,
            );
            render_menu_cursor_overlay(ctx, &palette);
        }
    });

    let primitives = egui_ctx.tessellate(full_output.shapes, full_output.pixels_per_point);
    if let Some(ref mut renderer) = ui.renderer {
        unsafe {
            renderer.render(
                device,
                ctx_d3d,
                rtv,
                screen_size,
                &full_output.textures_delta,
                &primitives,
            );
        }
    }
}

fn render_watermark(ctx: &Context, p: &StrainPalette, elapsed_secs: f32) {
    let (show_wm, toggle_vk) = config::read(|cfg| (cfg.show_watermark, cfg.menu_toggle_vk));
    if !show_wm && !state::is_menu_open() {
        return;
    }

    let sway = (elapsed_secs * 1.6).sin() * 0.06;

    egui::Area::new(Id::new("dank_watermark"))
        .order(Order::Foreground)
        .anchor(Align2::LEFT_TOP, Vec2::new(14.0, 14.0))
        .interactable(false)
        .show(ctx, |ui| {
            Frame::none()
                .fill(with_alpha(p.panel, 235))
                .stroke(Stroke::new(1.0_f32, with_alpha(p.kush, 110)))
                .rounding(Rounding::same(999.0))
                .inner_margin(Margin::symmetric(14.0, 7.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let (leaf_rect, _) =
                            ui.allocate_exact_size(Vec2::new(17.0, 17.0), Sense::hover());
                        paint_cannabis_leaf(
                            ui.painter(),
                            leaf_rect.center(),
                            16.0,
                            p.kush,
                            sway,
                        );

                        ui.spacing_mut().item_spacing.x = 0.0;
                        ui.label(
                            RichText::new("DANK")
                                .strong()
                                .color(Color32::WHITE)
                                .size(13.5),
                        );
                        ui.label(RichText::new("EFT").strong().color(p.kush).size(13.5));
                        ui.spacing_mut().item_spacing.x = 6.0;
                        ui.add_space(6.0);

                        ui.label(RichText::new("·").size(13.5).color(p.mute));
                        let key_str = keybinds::vk_name(toggle_vk);
                        let status = if state::is_menu_open() {
                            "ACTIVE"
                        } else {
                            "READY"
                        };
                        ui.label(
                            RichText::new(format!("[{}] {}", key_str, status))
                                .monospace()
                                .size(12.5)
                                .color(p.soft),
                        );
                    });
                });
        });
}

const PLAYER_GROUPS: &[FeatureGroup] = &[
    FeatureGroup::CoreOffline,
    FeatureGroup::Survival,
    FeatureGroup::Movement,
    FeatureGroup::Camera,
    FeatureGroup::TimeAndPhysics,
    FeatureGroup::Utility,
    FeatureGroup::Actions,
];

const COMBAT_GROUPS: &[FeatureGroup] = &[
    FeatureGroup::CombatWeapons,
    FeatureGroup::CombatAmmo,
    FeatureGroup::CombatAimbot,
];

const VISUALS_GROUPS: &[FeatureGroup] = &[
    FeatureGroup::VisualsPlayers,
    FeatureGroup::VisualsWorld,
    FeatureGroup::VisualsOptics,
];

const ALL_GROUPS: &[FeatureGroup] = &[
    FeatureGroup::CoreOffline,
    FeatureGroup::Survival,
    FeatureGroup::Movement,
    FeatureGroup::Camera,
    FeatureGroup::TimeAndPhysics,
    FeatureGroup::Utility,
    FeatureGroup::Actions,
    FeatureGroup::CombatWeapons,
    FeatureGroup::CombatAmmo,
    FeatureGroup::CombatAimbot,
    FeatureGroup::VisualsPlayers,
    FeatureGroup::VisualsWorld,
    FeatureGroup::VisualsOptics,
];

fn render_main_window(
    ctx: &Context,
    p: &StrainPalette,
    elapsed_secs: f32,
    active_tab: &mut FeatureTab,
    search_query: &mut String,
    favorites_only: &mut bool,
    expanded_settings: &mut HashSet<&'static str>,
) {
    let sway = (elapsed_secs * 1.6).sin() * 0.07;

    const WINDOW_WIDTH: f32 = 680.0;
    const WINDOW_HEIGHT: f32 = 580.0;
    const BODY_HEIGHT: f32 = 445.0;

    egui::Window::new("dank_eft_shell")
        .id(Id::new("dank_main_window"))
        .title_bar(false)
        .default_pos(Pos2::new(140.0, 110.0))
        .fixed_size(Vec2::new(WINDOW_WIDTH, WINDOW_HEIGHT))
        .resizable(false)
        .frame(
            Frame::none()
                .fill(p.panel)
                .stroke(Stroke::new(1.0_f32, p.line))
                .rounding(Rounding::same(20.0))
                .inner_margin(Margin::same(0.0)),
        )
        .show(ctx, |ui| {
            ui.set_width(WINDOW_WIDTH);
            // Subtle large background leaf watermark in bottom-right of window shell
            let win_rect = ui.max_rect();
            paint_cannabis_leaf(
                ui.painter(),
                Pos2::new(win_rect.right() - 48.0, win_rect.bottom() - 56.0),
                120.0,
                with_alpha(p.kush, 12),
                0.0,
            );

            // =========================================================================
            // 1. TOP WINDOW CHROME BAR (Matches DankLoader Titlebar)
            // =========================================================================
            Frame::none()
                .fill(p.panel_2)
                .rounding(Rounding {
                    nw: 20.0,
                    ne: 20.0,
                    sw: 0.0,
                    se: 0.0,
                })
                .inner_margin(Margin::symmetric(22.0, 12.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        // Left brand identity: CannabisLeafGraphic + DANKEFT + v0.1.0 (unbordered)
                        let (leaf_rect, _) =
                            ui.allocate_exact_size(Vec2::new(22.0, 22.0), Sense::hover());
                        paint_cannabis_leaf(
                            ui.painter(),
                            leaf_rect.center(),
                            20.0,
                            p.kush,
                            sway,
                        );

                        ui.spacing_mut().item_spacing.x = 0.0;
                        ui.label(
                            RichText::new("DANK")
                                .strong()
                                .size(17.0)
                                .color(Color32::WHITE),
                        );
                        ui.label(RichText::new("EFT").strong().size(17.0).color(p.kush));
                        ui.spacing_mut().item_spacing.x = 8.0;
                        ui.add_space(6.0);

                        // Version text without border box
                        ui.label(
                            RichText::new("v0.1.0")
                                .monospace()
                                .size(13.0)
                                .color(p.kush),
                        );

                        // Right chrome: Strain Theme Swatches + Close Button
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            // Close button (circular pill with vector-drawn X)
                            let (close_rect, close_resp) =
                                ui.allocate_exact_size(Vec2::new(26.0, 26.0), Sense::click());
                            let close_hovered = close_resp.hovered();
                            ui.painter().rect(
                                close_rect,
                                Rounding::same(999.0),
                                if close_hovered { p.panel } else { p.bg },
                                Stroke::new(
                                    1.0_f32,
                                    if close_hovered { p.kush } else { p.line },
                                ),
                            );
                            let c = close_rect.center();
                            let d = 4.2_f32;
                            let x_stroke = Stroke::new(
                                1.6_f32,
                                if close_hovered { p.frost } else { p.mute },
                            );
                            ui.painter().line_segment(
                                [Pos2::new(c.x - d, c.y - d), Pos2::new(c.x + d, c.y + d)],
                                x_stroke,
                            );
                            ui.painter().line_segment(
                                [Pos2::new(c.x + d, c.y - d), Pos2::new(c.x - d, c.y + d)],
                                x_stroke,
                            );
                            if close_resp.on_hover_text("Close Menu (F2)").clicked() {
                                state::set_menu_open(false);
                            }

                            // Strain theme selector pill (OG Kush, Purple Haze, Blue Dream, Sour Diesel, Northern Lights)
                            Frame::none()
                                .fill(p.bg)
                                .stroke(Stroke::new(1.0_f32, p.line))
                                .rounding(Rounding::same(999.0))
                                .inner_margin(Margin::symmetric(12.0, 5.0))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 6.0;
                                        for strain in ALL_STRAINS.iter().rev() {
                                            let is_selected = strain.id == p.id;
                                            let radius = if is_selected { 6.0 } else { 4.8 };
                                            let (dot_rect, dot_resp) = ui.allocate_exact_size(
                                                Vec2::new(14.0, 14.0),
                                                Sense::click(),
                                            );
                                            let dot_color = if is_selected || dot_resp.hovered() {
                                                strain.kush
                                            } else {
                                                with_alpha(strain.kush, 175)
                                            };
                                            ui.painter().circle_filled(
                                                dot_rect.center(),
                                                radius,
                                                dot_color,
                                            );
                                            if is_selected {
                                                ui.painter().circle_stroke(
                                                    dot_rect.center(),
                                                    radius + 1.5,
                                                    Stroke::new(1.2_f32, p.frost),
                                                );
                                            }
                                            if dot_resp
                                                .on_hover_text(format!("Theme: {}", strain.name))
                                                .clicked()
                                            {
                                                config::write(|cfg| {
                                                    cfg.strain_theme = strain.id.to_string();
                                                });
                                            }
                                        }
                                        ui.label(
                                            RichText::new("THEME")
                                                .monospace()
                                                .size(11.5)
                                                .color(p.mute),
                                        );
                                    });
                                });
                        });
                    });
                });

            // Horizontal divider line under titlebar
            let sep_rect = ui.allocate_space(Vec2::new(ui.available_width(), 1.0)).1;
            ui.painter().rect_filled(sep_rect, Rounding::ZERO, p.line);

            // =========================================================================
            // 2. NAVIGATION PILL BAR & SEARCH FILTER (Matches DankLoader Auth/Tab Bar)
            // =========================================================================
            Frame::none()
                .fill(p.panel)
                .inner_margin(Margin::symmetric(22.0, 10.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        // Pill tab group container
                        Frame::none()
                            .fill(p.bg)
                            .stroke(Stroke::new(1.0_f32, p.line))
                            .rounding(Rounding::same(999.0))
                            .inner_margin(Margin::symmetric(5.0, 4.0))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 4.0;
                                    for tab in [
                                        FeatureTab::Player,
                                        FeatureTab::Combat,
                                        FeatureTab::Visuals,
                                    ] {
                                        let selected = *active_tab == tab && !*favorites_only;
                                        let fill = if selected {
                                            p.kush
                                        } else {
                                            Color32::TRANSPARENT
                                        };
                                        let text_col = if selected { p.ink } else { p.mute };

                                        if dank_pill_button(
                                            ui,
                                            tab.label(),
                                            FontId::new(13.5, FontFamily::Proportional),
                                            text_col,
                                            fill,
                                            Stroke::NONE,
                                            74.0,
                                            26.0,
                                            12.0,
                                            p.kush,
                                        )
                                        .clicked()
                                        {
                                            *active_tab = tab;
                                            *favorites_only = false;
                                        }
                                    }

                                    let fav_fill = if *favorites_only {
                                        p.kush
                                    } else {
                                        Color32::TRANSPARENT
                                    };
                                    let fav_col = if *favorites_only { p.ink } else { p.mute };

                                    if dank_pill_button(
                                        ui,
                                        "★ Saved",
                                        FontId::new(13.5, FontFamily::Proportional),
                                        fav_col,
                                        fav_fill,
                                        Stroke::NONE,
                                        76.0,
                                        26.0,
                                        12.0,
                                        p.kush,
                                    )
                                    .clicked()
                                    {
                                        *favorites_only = !*favorites_only;
                                    }
                                });
                            });

                        // Search input box on the right
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if !search_query.is_empty() {
                                let (clr_rect, clr_resp) =
                                    ui.allocate_exact_size(Vec2::new(22.0, 22.0), Sense::click());
                                ui.painter().rect(
                                    clr_rect,
                                    Rounding::same(999.0),
                                    p.bg,
                                    Stroke::new(1.0_f32, p.line),
                                );
                                let c = clr_rect.center();
                                let d = 3.5_f32;
                                let x_stroke = Stroke::new(1.4_f32, p.mute);
                                ui.painter().line_segment(
                                    [Pos2::new(c.x - d, c.y - d), Pos2::new(c.x + d, c.y + d)],
                                    x_stroke,
                                );
                                ui.painter().line_segment(
                                    [Pos2::new(c.x + d, c.y - d), Pos2::new(c.x - d, c.y + d)],
                                    x_stroke,
                                );
                                if clr_resp.on_hover_text("Clear filter").clicked() {
                                    search_query.clear();
                                }
                            }

                            ui.add(
                                egui::TextEdit::singleline(search_query)
                                    .hint_text("Search features...")
                                    .desired_width(ui.available_width()),
                            );
                        });
                    });
                });

            let sep2_rect = ui.allocate_space(Vec2::new(ui.available_width(), 1.0)).1;
            ui.painter().rect_filled(sep2_rect, Rounding::ZERO, p.line);

            // =========================================================================
            // 3. SCROLLABLE FEATURE CARDS AREA (Matches dank-game-card)
            // =========================================================================
            ui.allocate_ui(Vec2::new(WINDOW_WIDTH, BODY_HEIGHT), |ui| {
                Frame::none()
                    .inner_margin(Margin::symmetric(22.0, 12.0))
                    .show(ui, |ui| {
                        let query_lower = search_query.trim().to_ascii_lowercase();
                        let active_groups: &[FeatureGroup] =
                            if *favorites_only || !query_lower.is_empty() {
                                ALL_GROUPS
                            } else {
                                match *active_tab {
                                    FeatureTab::Player => PLAYER_GROUPS,
                                    FeatureTab::Combat => COMBAT_GROUPS,
                                    FeatureTab::Visuals => VISUALS_GROUPS,
                                }
                            };

                        ScrollArea::vertical()
                            .max_height(BODY_HEIGHT - 24.0)
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                // Reserve right-side margin so cards never collide with scrollbar
                                let content_width = (ui.available_width() - 14.0).max(100.0);
                                ui.set_max_width(content_width);

                                let mut reg = features::REGISTRY.lock();
                                let mut cfg_snap = config::snapshot();
                                let mut cfg_dirty = false;

                                for group in active_groups {
                                    let matching_indices: Vec<usize> = reg
                                        .features_mut()
                                        .iter()
                                        .enumerate()
                                        .filter(|(_, f)| {
                                            if f.group() != *group {
                                                return false;
                                            }
                                            if *favorites_only
                                                && !cfg_snap
                                                    .favorites
                                                    .iter()
                                                    .any(|fav| fav == f.id())
                                            {
                                                return false;
                                            }
                                            if !query_lower.is_empty() {
                                                let n = f.name().to_ascii_lowercase();
                                                let d = f.description().to_ascii_lowercase();
                                                if !n.contains(&query_lower)
                                                    && !d.contains(&query_lower)
                                                {
                                                    return false;
                                                }
                                            }
                                            true
                                        })
                                        .map(|(i, _)| i)
                                        .collect();

                                    if matching_indices.is_empty() {
                                        continue;
                                    }

                                    // Section Header with vector circle dot
                                    ui.horizontal(|ui| {
                                        let (dot_r, _) = ui.allocate_exact_size(
                                            Vec2::new(8.0, 12.0),
                                            Sense::hover(),
                                        );
                                        ui.painter().circle_filled(
                                            dot_r.center(),
                                            3.0,
                                            p.kush,
                                        );
                                        ui.label(
                                            RichText::new(group.label().to_uppercase())
                                                .monospace()
                                                .size(12.0)
                                                .strong()
                                                .color(p.kush),
                                        );
                                    });
                                    ui.add_space(2.5);

                                    for idx in matching_indices {
                                        let feat = &mut reg.features_mut()[idx];
                                        let feat_id = feat.id();
                                        let is_active =
                                            feat.is_always_active() || feat.is_enabled(&cfg_snap);

                                        let card_border = if is_active {
                                            with_alpha(p.kush, 145)
                                        } else {
                                            p.line
                                        };
                                        let card_fill = if is_active { p.panel_2 } else { p.bg };

                                        Frame::none()
                                            .fill(card_fill)
                                            .stroke(Stroke::new(1.0_f32, card_border))
                                            .rounding(Rounding::same(9.0))
                                            .inner_margin(Margin::symmetric(12.0, 7.0))
                                            .show(ui, |ui| {
                                                let card_inner_width =
                                                    (content_width - 24.0).max(120.0);
                                                ui.set_width(card_inner_width);

                                                // Allocate a fixed-height card header rect so both the left text stack
                                                // and the right-side controls are vertically centered inside the card.
                                                let header_height = 36.0;
                                                let (header_rect, _) = ui.allocate_exact_size(
                                                    Vec2::new(card_inner_width, header_height),
                                                    Sense::hover(),
                                                );

                                                let title_y = header_rect.min.y + 9.0;
                                                let desc_y = header_rect.min.y + 27.5;

                                                // 1. Left column: Favorite Star + Feature Title (top line) & Description (bottom line)
                                                let is_fav = cfg_snap
                                                    .favorites
                                                    .iter()
                                                    .any(|fav| fav == feat_id);
                                                let star_label = if is_fav { "★" } else { "☆" };
                                                let star_color =
                                                    if is_fav { p.resin } else { p.mute };

                                                let star_rect = Rect::from_center_size(
                                                    Pos2::new(header_rect.min.x + 8.0, title_y),
                                                    Vec2::new(18.0, 18.0),
                                                );
                                                let star_resp = ui
                                                    .interact(
                                                        star_rect,
                                                        Id::new(("fav_star", feat_id)),
                                                        Sense::click(),
                                                    )
                                                    .on_hover_text("Save to Favorites");
                                                if star_resp.clicked() {
                                                    if is_fav {
                                                        cfg_snap
                                                            .favorites
                                                            .retain(|x| x != feat_id);
                                                    } else {
                                                        cfg_snap
                                                            .favorites
                                                            .push(feat_id.to_string());
                                                    }
                                                    cfg_dirty = true;
                                                }

                                                if ui.is_rect_visible(header_rect) {
                                                    ui.painter().text(
                                                        star_rect.center(),
                                                        Align2::CENTER_CENTER,
                                                        star_label,
                                                        FontId::new(13.5, FontFamily::Proportional),
                                                        if star_resp.hovered() {
                                                            p.kush
                                                        } else {
                                                            star_color
                                                        },
                                                    );
                                                }

                                                // 2. Right column: Controls vertically centered across the entire card header height
                                                let controls_resp = ui.allocate_new_ui(
                                                    UiBuilder::new()
                                                        .max_rect(header_rect)
                                                        .layout(Layout::right_to_left(
                                                            Align::Center,
                                                        )),
                                                    |ui| {
                                                        ui.spacing_mut().item_spacing.x = 6.0;

                                                        if feat.is_always_active() {
                                                            let badge_w = 88.0;
                                                            let badge_h = 22.0;
                                                            let (badge_rect, _) = ui
                                                                .allocate_exact_size(
                                                                    Vec2::new(badge_w, badge_h),
                                                                    Sense::hover(),
                                                                );
                                                            if ui.is_rect_visible(badge_rect) {
                                                                ui.painter().rect(
                                                                    badge_rect,
                                                                    Rounding::same(999.0),
                                                                    with_alpha(p.kush, 32),
                                                                    Stroke::new(
                                                                        1.0_f32,
                                                                        with_alpha(p.kush, 120),
                                                                    ),
                                                                );
                                                                ui.painter().circle_filled(
                                                                    Pos2::new(
                                                                        badge_rect.left() + 11.0,
                                                                        badge_rect.center().y,
                                                                    ),
                                                                    2.8,
                                                                    p.kush,
                                                                );
                                                                ui.painter().text(
                                                                    Pos2::new(
                                                                        badge_rect.left() + 19.0,
                                                                        badge_rect.center().y,
                                                                    ),
                                                                    Align2::LEFT_CENTER,
                                                                    "LOCKED ON",
                                                                    FontId::new(
                                                                        10.5,
                                                                        FontFamily::Monospace,
                                                                    ),
                                                                    p.kush,
                                                                );
                                                            }
                                                        } else if feat.is_action() {
                                                            if dank_pill_button(
                                                                ui,
                                                                "▶ Run",
                                                                FontId::new(
                                                                    11.5,
                                                                    FontFamily::Proportional,
                                                                ),
                                                                p.ink,
                                                                p.kush,
                                                                Stroke::NONE,
                                                                58.0,
                                                                22.0,
                                                                10.0,
                                                                p.kush,
                                                            )
                                                            .clicked()
                                                            {
                                                                feat.execute(&mut cfg_snap);
                                                                cfg_dirty = true;
                                                            }
                                                        } else {
                                                            let mut enabled =
                                                                feat.is_enabled(&cfg_snap);
                                                            if dank_switch(ui, &mut enabled, p)
                                                                .changed()
                                                            {
                                                                feat.set_enabled(
                                                                    &mut cfg_snap,
                                                                    enabled,
                                                                );
                                                                cfg_dirty = true;
                                                            }
                                                        }

                                                        // Options drawer button
                                                        if feat.has_settings_ui() {
                                                            let is_open =
                                                                expanded_settings.contains(feat_id);
                                                            let opt_label = if is_open {
                                                                "▾ Tuning"
                                                            } else {
                                                                "▸ Tuning"
                                                            };
                                                            if dank_pill_button(
                                                                ui,
                                                                opt_label,
                                                                FontId::new(
                                                                    11.5,
                                                                    FontFamily::Proportional,
                                                                ),
                                                                if is_open {
                                                                    p.kush
                                                                } else {
                                                                    p.soft
                                                                },
                                                                p.panel,
                                                                Stroke::new(
                                                                    1.0_f32,
                                                                    if is_open {
                                                                        p.kush
                                                                    } else {
                                                                        p.line
                                                                    },
                                                                ),
                                                                64.0,
                                                                22.0,
                                                                10.0,
                                                                p.kush,
                                                            )
                                                            .clicked()
                                                            {
                                                                if is_open {
                                                                    expanded_settings
                                                                        .remove(feat_id);
                                                                } else {
                                                                    expanded_settings
                                                                        .insert(feat_id);
                                                                }
                                                            }
                                                        }

                                                        // Keybind pill button
                                                        if !feat.is_always_active() {
                                                            let capturing =
                                                                keybinds::is_capturing_feature(
                                                                    feat_id,
                                                                );
                                                            let vk = cfg_snap
                                                                .feature_hotkeys
                                                                .get(feat_id)
                                                                .copied()
                                                                .unwrap_or(0);
                                                            let btn_text = if capturing {
                                                                "Press Key...".to_string()
                                                            } else if vk != 0 {
                                                                keybinds::vk_name(vk)
                                                            } else {
                                                                "Bind".to_string()
                                                            };

                                                            let resp = dank_pill_button(
                                                                ui,
                                                                &btn_text,
                                                                FontId::new(
                                                                    11.5,
                                                                    FontFamily::Monospace,
                                                                ),
                                                                if capturing || vk != 0 {
                                                                    p.kush
                                                                } else {
                                                                    p.mute
                                                                },
                                                                p.panel,
                                                                Stroke::new(
                                                                    1.0_f32,
                                                                    if capturing {
                                                                        p.kush
                                                                    } else {
                                                                        p.line
                                                                    },
                                                                ),
                                                                46.0,
                                                                22.0,
                                                                9.0,
                                                                p.kush,
                                                            )
                                                            .on_hover_text(
                                                                "Left-click to bind hotkey · Right-click or Esc to clear",
                                                            );
                                                            if resp.clicked() {
                                                                keybinds::start_capture_feature(
                                                                    feat_id,
                                                                );
                                                            } else if resp.secondary_clicked() {
                                                                cfg_snap
                                                                    .feature_hotkeys
                                                                    .remove(feat_id);
                                                                cfg_dirty = true;
                                                            }
                                                        }
                                                    },
                                                );

                                                // 3. Title + description, clipped so they never run under the right-side controls
                                                if ui.is_rect_visible(header_rect) {
                                                    let controls_left =
                                                        controls_resp.response.rect.left();
                                                    let text_clip = Rect::from_min_max(
                                                        header_rect.min,
                                                        Pos2::new(
                                                            (controls_left - 8.0)
                                                                .max(header_rect.min.x + 40.0),
                                                            header_rect.max.y,
                                                        ),
                                                    );
                                                    let text_painter =
                                                        ui.painter().with_clip_rect(text_clip);
                                                    text_painter.text(
                                                        Pos2::new(
                                                            header_rect.min.x + 22.0,
                                                            title_y,
                                                        ),
                                                        Align2::LEFT_CENTER,
                                                        feat.name(),
                                                        FontId::new(13.5, FontFamily::Proportional),
                                                        p.frost,
                                                    );
                                                    text_painter.text(
                                                        Pos2::new(
                                                            header_rect.min.x + 22.0,
                                                            desc_y,
                                                        ),
                                                        Align2::LEFT_CENTER,
                                                        feat.description(),
                                                        FontId::new(11.5, FontFamily::Proportional),
                                                        p.soft,
                                                    );
                                                }

                                                // Expandable settings drawer
                                                if feat.has_settings_ui()
                                                    && expanded_settings.contains(feat_id)
                                                {
                                                    ui.add_space(6.0);
                                                    let div = ui
                                                        .allocate_space(Vec2::new(
                                                            ui.available_width(),
                                                            1.0,
                                                        ))
                                                        .1;
                                                    ui.painter().rect_filled(
                                                        div,
                                                        Rounding::ZERO,
                                                        p.line,
                                                    );
                                                    ui.add_space(6.0);
                                                    if feat.render_settings_ui(ui, &mut cfg_snap) {
                                                        cfg_dirty = true;
                                                    }
                                                }
                                            });

                                        ui.add_space(3.5);
                                    }

                                    ui.add_space(6.0);
                                }

                                if cfg_dirty {
                                    config::write(|real_cfg| {
                                        *real_cfg = cfg_snap;
                                    });
                                }
                            });
                    });
            });

            // =========================================================================
            // 4. COMPACT DANKLOADER FOOTER BAR (Live Diagnostics & Raid Status)
            // =========================================================================
            let sep3_rect = ui.allocate_space(Vec2::new(ui.available_width(), 1.0)).1;
            ui.painter().rect_filled(sep3_rect, Rounding::ZERO, p.line);

            Frame::none()
                .fill(p.panel_2)
                .rounding(Rounding {
                    nw: 0.0,
                    ne: 0.0,
                    sw: 20.0,
                    se: 20.0,
                })
                .inner_margin(Margin::symmetric(22.0, 9.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let (active_hooks, total_hooks, crit_failed) = diagnostics::summary();
                        let status_col = if crit_failed == 0 { p.kush } else { p.ember };
                        let (dot_r, _) =
                            ui.allocate_exact_size(Vec2::new(10.0, 14.0), Sense::hover());
                        ui.painter().circle_filled(dot_r.center(), 3.8, status_col);

                        let diag_resp = ui.label(
                            RichText::new(format!(
                                "Offline Protected · {}/{} Hooks Active",
                                active_hooks, total_hooks
                            ))
                            .monospace()
                            .size(12.5)
                            .color(p.frost),
                        );
                        let failed = diagnostics::failed_hooks();
                        if !failed.is_empty() {
                            diag_resp.on_hover_text(format!(
                                "Unresolved optional hooks:\n- {}",
                                failed.join("\n- ")
                            ));
                        }

                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let mut show_wm = config::read(|cfg| cfg.show_watermark);
                            if ui
                                .checkbox(
                                    &mut show_wm,
                                    RichText::new("Watermark").monospace().size(12.5).color(p.mute),
                                )
                                .changed()
                            {
                                config::write(|cfg| cfg.show_watermark = show_wm);
                            }

                            ui.label(RichText::new("·").size(12.5).color(p.mute));

                            let raid_status = if world::is_alive() {
                                ("In Raid (Alive)", p.kush)
                            } else if world::is_in_game() {
                                ("In Raid", p.resin)
                            } else {
                                ("Menu / Hideout", p.soft)
                            };
                            ui.label(
                                RichText::new(raid_status.0)
                                    .monospace()
                                    .size(12.5)
                                    .color(raid_status.1),
                            );
                        });
                    });
                });
        });
}

/// Renders a crisp custom pointer cursor on the foreground layer when the menu is open,
/// ensuring the cursor is always visible even during raid transitions or when Unity locks the hardware cursor.
fn render_menu_cursor_overlay(ctx: &Context, p: &StrainPalette) {
    let Some(pos) = ctx.input(|i| i.pointer.latest_pos()) else {
        return;
    };

    let painter = ctx.layer_painter(egui::LayerId::new(
        Order::Tooltip,
        Id::new("dank_cursor_overlay"),
    ));

    let tip = pos;
    let p1 = Pos2::new(tip.x, tip.y + 15.0);
    let p2 = Pos2::new(tip.x + 4.2, tip.y + 11.5);
    let p3 = Pos2::new(tip.x + 10.5, tip.y + 11.5);

    painter.add(egui::Shape::convex_polygon(
        vec![tip, p1, p2, p3],
        p.kush,
        Stroke::new(1.2_f32, p.ink),
    ));
}
