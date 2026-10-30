use egui::epaint::PathShape;
use egui::{Color32, Context, Pos2, Rounding, Shape, Stroke, Style, Vec2, Visuals};

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct StrainPalette {
    pub id: &'static str,
    pub name: &'static str,
    pub bg: Color32,
    pub panel: Color32,
    pub panel_2: Color32,
    pub line: Color32,
    pub kush: Color32,
    pub haze: Color32,
    pub resin: Color32,
    pub ember: Color32,
    pub frost: Color32,
    pub mute: Color32,
    pub soft: Color32,
    pub ink: Color32,
}

pub const STRAIN_OG: StrainPalette = StrainPalette {
    id: "og",
    name: "OG Kush",
    bg: Color32::from_rgb(0x06, 0x0a, 0x05),
    panel: Color32::from_rgb(0x0c, 0x13, 0x09),
    panel_2: Color32::from_rgb(0x12, 0x1c, 0x0e),
    line: Color32::from_rgb(0x22, 0x33, 0x1a),
    kush: Color32::from_rgb(0x8c, 0xff, 0x3a),
    haze: Color32::from_rgb(0xb5, 0x7c, 0xff),
    resin: Color32::from_rgb(0xff, 0xb0, 0x2e),
    ember: Color32::from_rgb(0xff, 0x5a, 0x2a),
    frost: Color32::from_rgb(0xea, 0xf6, 0xe0),
    mute: Color32::from_rgb(0x86, 0x99, 0x7a),
    soft: Color32::from_rgb(0xb9, 0xc9, 0xad),
    ink: Color32::from_rgb(0x08, 0x11, 0x04),
};

pub const STRAIN_HAZE: StrainPalette = StrainPalette {
    id: "haze",
    name: "Purple Haze",
    bg: Color32::from_rgb(0x09, 0x06, 0x0f),
    panel: Color32::from_rgb(0x12, 0x0c, 0x1a),
    panel_2: Color32::from_rgb(0x1a, 0x12, 0x26),
    line: Color32::from_rgb(0x2d, 0x21, 0x42),
    kush: Color32::from_rgb(0xc3, 0x8b, 0xff),
    haze: Color32::from_rgb(0xff, 0x6f, 0xd8),
    resin: Color32::from_rgb(0xff, 0xd1, 0x66),
    ember: Color32::from_rgb(0xff, 0x5a, 0x2a),
    frost: Color32::from_rgb(0xf2, 0xeb, 0xff),
    mute: Color32::from_rgb(0x9a, 0x89, 0xb0),
    soft: Color32::from_rgb(0xcb, 0xbd, 0xe0),
    ink: Color32::from_rgb(0x13, 0x08, 0x1f),
};

pub const STRAIN_DREAM: StrainPalette = StrainPalette {
    id: "dream",
    name: "Blue Dream",
    bg: Color32::from_rgb(0x04, 0x08, 0x0d),
    panel: Color32::from_rgb(0x0a, 0x12, 0x1a),
    panel_2: Color32::from_rgb(0x10, 0x1b, 0x26),
    line: Color32::from_rgb(0x1c, 0x2d, 0x3d),
    kush: Color32::from_rgb(0x5f, 0xd4, 0xff),
    haze: Color32::from_rgb(0x9d, 0xff, 0x7a),
    resin: Color32::from_rgb(0xff, 0xe0, 0x66),
    ember: Color32::from_rgb(0xff, 0x5a, 0x2a),
    frost: Color32::from_rgb(0xe8, 0xf4, 0xfc),
    mute: Color32::from_rgb(0x7f, 0x97, 0xaa),
    soft: Color32::from_rgb(0xb6, 0xca, 0xd8),
    ink: Color32::from_rgb(0x04, 0x10, 0x19),
};

pub const STRAIN_DIESEL: StrainPalette = StrainPalette {
    id: "diesel",
    name: "Sour Diesel",
    bg: Color32::from_rgb(0x0b, 0x09, 0x04),
    panel: Color32::from_rgb(0x15, 0x11, 0x0a),
    panel_2: Color32::from_rgb(0x1d, 0x17, 0x0d),
    line: Color32::from_rgb(0x35, 0x2a, 0x19),
    kush: Color32::from_rgb(0xff, 0xd2, 0x3a),
    haze: Color32::from_rgb(0xff, 0x6a, 0x3d),
    resin: Color32::from_rgb(0xb8, 0xff, 0x5a),
    ember: Color32::from_rgb(0xff, 0x5a, 0x2a),
    frost: Color32::from_rgb(0xfa, 0xf3, 0xe0),
    mute: Color32::from_rgb(0xa6, 0x98, 0x78),
    soft: Color32::from_rgb(0xd8, 0xcc, 0xae),
    ink: Color32::from_rgb(0x1a, 0x13, 0x02),
};

pub const STRAIN_LIGHTS: StrainPalette = StrainPalette {
    id: "lights",
    name: "Northern Lights",
    bg: Color32::from_rgb(0x03, 0x09, 0x0a),
    panel: Color32::from_rgb(0x09, 0x13, 0x14),
    panel_2: Color32::from_rgb(0x0f, 0x1c, 0x1d),
    line: Color32::from_rgb(0x1b, 0x31, 0x33),
    kush: Color32::from_rgb(0x4d, 0xff, 0xc3),
    haze: Color32::from_rgb(0xff, 0x7a, 0xd9),
    resin: Color32::from_rgb(0x9a, 0x8c, 0xff),
    ember: Color32::from_rgb(0xff, 0x5a, 0x2a),
    frost: Color32::from_rgb(0xe6, 0xfa, 0xf5),
    mute: Color32::from_rgb(0x7e, 0xa2, 0x9c),
    soft: Color32::from_rgb(0xb9, 0xd8, 0xd2),
    ink: Color32::from_rgb(0x03, 0x14, 0x0e),
};

pub const ALL_STRAINS: &[StrainPalette] = &[
    STRAIN_OG,
    STRAIN_HAZE,
    STRAIN_DREAM,
    STRAIN_DIESEL,
    STRAIN_LIGHTS,
];

pub fn palette_by_id(id: &str) -> StrainPalette {
    ALL_STRAINS
        .iter()
        .copied()
        .find(|s| s.id == id)
        .unwrap_or(STRAIN_OG)
}

pub fn with_alpha(c: Color32, a: u8) -> Color32 {
    let [r, g, b, _] = c.to_srgba_unmultiplied();
    Color32::from_rgba_unmultiplied(r, g, b, a)
}

pub fn install_fonts(ctx: &Context) {
    let mut fonts = egui::FontDefinitions::default();

    fonts.font_data.insert(
        "noto_medium".to_owned(),
        egui::FontData::from_static(include_bytes!("../../assets/fonts/NotoSans-Medium.ttf")).into(),
    );
    fonts.font_data.insert(
        "noto_bold".to_owned(),
        egui::FontData::from_static(include_bytes!("../../assets/fonts/NotoSans-Bold.ttf")).into(),
    );

    if let Some(prop) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
        prop.insert(0, "noto_medium".to_owned());
        prop.insert(1, "noto_bold".to_owned());
    }

    if let Some(mono) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
        mono.insert(0, "noto_medium".to_owned());
    }

    ctx.set_fonts(fonts);
}

pub fn apply_strain_theme(ctx: &Context, p: &StrainPalette) {
    let mut style: Style = (*ctx.style()).clone();
    let mut visuals = Visuals::dark();

    style.text_styles = [
        (
            egui::TextStyle::Heading,
            egui::FontId::new(18.5, egui::FontFamily::Proportional),
        ),
        (
            egui::TextStyle::Body,
            egui::FontId::new(14.5, egui::FontFamily::Proportional),
        ),
        (
            egui::TextStyle::Monospace,
            egui::FontId::new(13.5, egui::FontFamily::Monospace),
        ),
        (
            egui::TextStyle::Button,
            egui::FontId::new(14.0, egui::FontFamily::Proportional),
        ),
        (
            egui::TextStyle::Small,
            egui::FontId::new(12.5, egui::FontFamily::Proportional),
        ),
    ]
    .into();

    visuals.window_fill = p.panel;
    visuals.panel_fill = p.panel;
    visuals.extreme_bg_color = p.bg;
    visuals.faint_bg_color = p.panel_2;
    visuals.override_text_color = Some(p.frost);

    visuals.window_rounding = Rounding::same(20.0);
    visuals.menu_rounding = Rounding::same(12.0);
    visuals.window_stroke = Stroke::new(1.0_f32, p.line);

    visuals.selection.bg_fill = with_alpha(p.kush, 65);
    visuals.selection.stroke = Stroke::new(1.0_f32, p.kush);

    visuals.widgets.noninteractive.bg_fill = p.panel_2;
    visuals.widgets.noninteractive.weak_bg_fill = p.panel_2;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.line);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.frost);
    visuals.widgets.noninteractive.rounding = Rounding::same(10.0);

    visuals.widgets.inactive.bg_fill = p.bg;
    visuals.widgets.inactive.weak_bg_fill = p.panel_2;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.line);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.soft);
    visuals.widgets.inactive.rounding = Rounding::same(10.0);

    visuals.widgets.hovered.bg_fill = p.panel_2;
    visuals.widgets.hovered.weak_bg_fill = p.panel_2;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.kush);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.kush);
    visuals.widgets.hovered.rounding = Rounding::same(10.0);

    visuals.widgets.active.bg_fill = p.kush;
    visuals.widgets.active.weak_bg_fill = p.kush;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, p.kush);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.ink);
    visuals.widgets.active.rounding = Rounding::same(10.0);

    style.visuals = visuals;
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.button_padding = egui::vec2(8.0, 3.0);
    style.spacing.window_margin = egui::Margin::same(0.0);
    style.spacing.scroll.bar_width = 6.0;
    style.spacing.scroll.bar_inner_margin = 6.0;
    style.spacing.scroll.bar_outer_margin = 2.0;

    ctx.set_style(style);
}

/// Exact 7-leaflet DANK Army leaf from `dank-loader-tauri/ui/src/components/CannabisLeafGraphic.tsx`:
/// `LEAFLETS = [[0, 96, 13], [28, 80, 12], [-28, 80, 12], [58, 60, 10], [-58, 60, 10], [96, 34, 7], [-96, 34, 7]]`
/// `M0 0 C w (-0.3*l) (0.9*w) (-0.75*l) 0 (-l) C (-0.9*w) (-0.75*l) (-w) (-0.3*l) 0 0Z`
pub fn paint_cannabis_leaf(
    painter: &egui::Painter,
    center: Pos2,
    size: f32,
    color: Color32,
    sway_radians: f32,
) {
    const LEAFLETS: [(f32, f32, f32); 7] = [
        (0.0, 96.0, 13.0),
        (28.0, 80.0, 12.0),
        (-28.0, 80.0, 12.0),
        (58.0, 60.0, 10.0),
        (-58.0, 60.0, 10.0),
        (96.0, 34.0, 7.0),
        (-96.0, 34.0, 7.0),
    ];

    // ViewBox in CannabisLeafGraphic.tsx is "-55 -105 110 115", so total height is ~115 units
    // and origin (0, 0) sits near the bottom stem base (+40% down from visual center).
    let scale = size / 115.0;
    let origin = Pos2::new(center.x, center.y + size * 0.34);

    let transform_pt = |x: f32, y: f32, angle_deg: f32| -> Pos2 {
        let rad = angle_deg.to_radians() + sway_radians;
        let (s, c) = rad.sin_cos();
        let rx = x * c - y * s;
        let ry = x * s + y * c;
        Pos2::new(origin.x + rx * scale, origin.y + ry * scale)
    };

    let cubic = |p0: (f32, f32),
                 p1: (f32, f32),
                 p2: (f32, f32),
                 p3: (f32, f32),
                 t: f32|
     -> (f32, f32) {
        let u = 1.0 - t;
        let tt = t * t;
        let uu = u * u;
        let uuu = uu * u;
        let ttt = tt * t;
        let x = uuu * p0.0 + 3.0 * uu * t * p1.0 + 3.0 * u * tt * p2.0 + ttt * p3.0;
        let y = uuu * p0.1 + 3.0 * uu * t * p1.1 + 3.0 * u * tt * p2.1 + ttt * p3.1;
        (x, y)
    };

    for &(angle, l, w) in &LEAFLETS {
        let mut pts = Vec::with_capacity(14);
        // Right side cubic curve: (0,0) -> (w, -0.3l) -> (0.9w, -0.75l) -> (0, -l)
        for i in 0..=6 {
            let t = i as f32 / 6.0;
            let (x, y) = cubic((0.0, 0.0), (w, -l * 0.3), (w * 0.9, -l * 0.75), (0.0, -l), t);
            pts.push(transform_pt(x, y, angle));
        }
        // Left side cubic curve: (0,-l) -> (-0.9w, -0.75l) -> (-w, -0.3l) -> (0, 0)
        for i in 1..6 {
            let t = i as f32 / 6.0;
            let (x, y) = cubic(
                (0.0, -l),
                (-w * 0.9, -l * 0.75),
                (-w, -l * 0.3),
                (0.0, 0.0),
                t,
            );
            pts.push(transform_pt(x, y, angle));
        }
        painter.add(Shape::Path(PathShape::convex_polygon(
            pts,
            color,
            Stroke::NONE,
        )));
    }

    // Stem: M0 0 L0 10
    let stem_top = transform_pt(0.0, 0.0, 0.0);
    let stem_bot = transform_pt(0.0, 12.0, 0.0);
    painter.line_segment(
        [stem_top, stem_bot],
        Stroke::new((3.8 * scale).max(1.2), color),
    );
}

/// Custom DankLoader-style pill toggle switch (`--kush` track with `--ink` knob when ON).
pub fn dank_switch(ui: &mut egui::Ui, on: &mut bool, p: &StrainPalette) -> egui::Response {
    let desired_size = Vec2::new(34.0, 18.0);
    let (rect, mut response) = ui.allocate_exact_size(desired_size, egui::Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }

    if ui.is_rect_visible(rect) {
        let how_on = ui.ctx().animate_bool_responsive(response.id, *on);
        let bg_color = if *on { p.kush } else { p.bg };
        let border_color = if response.hovered() {
            p.kush
        } else if *on {
            p.kush
        } else {
            p.line
        };

        let radius = 0.5 * rect.height();
        ui.painter().rect(
            rect,
            Rounding::same(radius),
            bg_color,
            Stroke::new(1.0_f32, border_color),
        );

        let circle_x = egui::lerp((rect.left() + radius)..=(rect.right() - radius), how_on);
        let center = Pos2::new(circle_x, rect.center().y);
        let knob_color = if *on {
            p.ink
        } else if response.hovered() {
            p.frost
        } else {
            p.mute
        };
        ui.painter()
            .circle_filled(center, radius - 3.5, knob_color);
    }

    response
}

/// Renders a rounded pill button with text mathematically centered (`Align2::CENTER_CENTER`) inside the pill.
pub fn dank_pill_button(
    ui: &mut egui::Ui,
    label: &str,
    font_id: egui::FontId,
    text_color: Color32,
    fill: Color32,
    stroke: Stroke,
    min_width: f32,
    height: f32,
    pad_x: f32,
    hover_border: Color32,
) -> egui::Response {
    let text_width = ui.fonts(|f| {
        f.layout_no_wrap(label.to_owned(), font_id.clone(), text_color)
            .size()
            .x
    });
    let width = (text_width + pad_x * 2.0).max(min_width);
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), egui::Sense::click());

    if ui.is_rect_visible(rect) {
        let draw_stroke = if response.hovered() && stroke != Stroke::NONE {
            Stroke::new(stroke.width, hover_border)
        } else {
            stroke
        };
        ui.painter()
            .rect(rect, Rounding::same(999.0), fill, draw_stroke);
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            label,
            font_id,
            text_color,
        );
    }

    response
}
