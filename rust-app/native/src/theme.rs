use egui::{Color32, CornerRadius, FontId, Painter, Pos2, Rect, Stroke, Vec2};

// ---------------------------------------------------------------- palette

/// Canvas outside every surface.
pub const BG: Color32 = Color32::from_rgb(10, 11, 13);
/// Body / sidebar surface from the Penpot redesign.
pub const BODY: Color32 = Color32::from_rgb(23, 28, 36);
pub const BG_2: Color32 = BODY;
/// Glass cards (Body #171c24 at 95%).
pub const PANEL: Color32 = Color32::from_rgb(23, 28, 36);
pub const PANEL_2: Color32 = Color32::from_rgb(20, 24, 33);
pub const PANEL_3: Color32 = Color32::from_rgb(28, 26, 22);
pub const CARD: Color32 = PANEL;
pub const CARD_2: Color32 = PANEL_2;
pub const CARD_ACTIVE: Color32 = PANEL_3;
/// Inputs and segmented controls.
pub const INPUT: Color32 = Color32::from_rgb(16, 20, 26);
/// Board area behind the hexes.
pub const SUNKEN: Color32 = Color32::from_rgb(11, 14, 19);
pub const BORDER: Color32 = Color32::from_rgb(35, 40, 51);
pub const BORDER_SOFT: Color32 = Color32::from_rgb(31, 37, 48);
pub const TEXT: Color32 = Color32::from_rgb(242, 243, 245);
pub const TEXT_SOFT: Color32 = Color32::from_rgb(199, 203, 209);
pub const MUTED: Color32 = Color32::from_rgb(138, 144, 153);
pub const MUTED_2: Color32 = Color32::from_rgb(95, 101, 110);
pub const GOLD: Color32 = Color32::from_rgb(214, 179, 106);
pub const GOLD_BRIGHT: Color32 = Color32::from_rgb(240, 205, 114);
pub const GOLD_DEEP: Color32 = Color32::from_rgb(23, 18, 8);
pub const BLUE: Color32 = Color32::from_rgb(99, 169, 255);
pub const GREEN: Color32 = Color32::from_rgb(70, 211, 137);
pub const RED: Color32 = Color32::from_rgb(229, 72, 77);
pub const VIOLET: Color32 = Color32::from_rgb(185, 140, 255);

/// Empty hex outlines: a light cool gray, shared by builder and overlay.
pub const HEX_EMPTY_LINE: Color32 = Color32::from_rgba_unmultiplied_const(154, 166, 188, 96);
pub const HEX_EMPTY_FILL_TOP: Color32 = Color32::from_rgba_unmultiplied_const(154, 166, 188, 26);
pub const HEX_EMPTY_FILL_BOTTOM: Color32 = Color32::from_rgba_unmultiplied_const(154, 166, 188, 8);
pub const HEX_EMPTY_GLYPH: Color32 = Color32::from_rgb(154, 166, 188);

pub fn line(alpha: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(255, 255, 255, alpha)
}

pub fn alpha(color: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), a)
}

// ---------------------------------------------------------------- costs & tiers

pub fn cost_color(cost: u8) -> Color32 {
    match cost {
        1 => Color32::from_rgb(0x9a, 0xa7, 0xb8),
        2 => Color32::from_rgb(0x47, 0xd4, 0x89),
        3 => Color32::from_rgb(0x4d, 0x9d, 0xff),
        4 => Color32::from_rgb(0xbd, 0x7b, 0xff),
        5 => Color32::from_rgb(0xf6, 0xbd, 0x55),
        7 => Color32::from_rgb(0xff, 0x7b, 0xce),
        _ => Color32::from_rgb(0x8a, 0x94, 0xa8),
    }
}

pub fn tier_color(tier: &str) -> Color32 {
    match tier {
        "bronze" => Color32::from_rgb(0xd3, 0x9a, 0x67),
        "silver" => Color32::from_rgb(0xc9, 0xd6, 0xe8),
        "gold" => Color32::from_rgb(0xf0, 0xcd, 0x72),
        "platinum" => Color32::from_rgb(0xd8, 0xb4, 0xff),
        "legendary" => Color32::from_rgb(0xff, 0x9f, 0x5a),
        _ => MUTED_2,
    }
}

pub fn tier_label(tier: &str) -> &'static str {
    match tier {
        "bronze" => "Bronce",
        "silver" => "Plata",
        "gold" => "Oro",
        "platinum" => "Prismático",
        "legendary" => "Único",
        _ => "Inactivo",
    }
}

// ---------------------------------------------------------------- stages

pub const STAGES: [(&str, &str, &str, &str); 3] = [
    (
        "early",
        "Temprano",
        "2-1 a 3-7",
        "Nivel 4-6. Busca unidades de coste 1-2 y una base sólida.",
    ),
    (
        "mid",
        "Medio",
        "4-1 a 5-1",
        "Nivel 7-8. Coloca tu carry y empieza a completar sinergias.",
    ),
    (
        "late",
        "Tardío",
        "5-2 al final",
        "Nivel 8-10. Tablero final, 2 estrellas y los items definitivos.",
    ),
];

pub fn stage_short(id: &str) -> &'static str {
    STAGES
        .iter()
        .find(|s| s.0 == id)
        .map(|s| s.1)
        .unwrap_or("Temprano")
}

// ---------------------------------------------------------------- painting

pub fn draw_star(painter: &Painter, center: Pos2, radius: f32, color: Color32) {
    // Small four-point diamond: reads as a star at tiny sizes and is convex.
    let r = radius;
    let s = radius * 0.32;
    let pts = vec![
        center + Vec2::new(0.0, -r),
        center + Vec2::new(s, 0.0),
        center + Vec2::new(0.0, r),
        center + Vec2::new(-s, 0.0),
    ];
    painter.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
}

pub fn draw_stars(painter: &Painter, center_x: f32, y: f32, count: u8, color: Color32) {
    let size = 3.2;
    let gap = 6.0;
    let total = gap * (count.saturating_sub(1)) as f32;
    let mut x = center_x - total / 2.0;
    for _ in 0..count.min(3) {
        draw_star(painter, Pos2::new(x, y), size, color);
        x += gap;
    }
}

pub fn draw_cost_badge(painter: &Painter, rect: Rect, cost: u8) {
    let c = cost_color(cost);
    painter.rect_filled(rect, CornerRadius::same(4), c);
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        cost.to_string(),
        FontId::proportional(9.0),
        Color32::from_rgb(8, 11, 19),
    );
}

/// Round cost badge used by the HTML board and inspector.
#[allow(dead_code)]
pub fn draw_cost_circle(painter: &Painter, center: Pos2, diameter: f32, cost: u8) {
    draw_cost_circle_alpha(painter, center, diameter, cost, 1.0);
}

pub fn draw_cost_circle_alpha(
    painter: &Painter,
    center: Pos2,
    diameter: f32,
    cost: u8,
    opacity: f32,
) {
    let a = opacity.clamp(0.0, 1.0);
    let c = cost_color(cost);
    painter.circle(
        center,
        diameter * 0.5,
        Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (255.0 * a) as u8),
        Stroke::new(
            1.0,
            Color32::from_rgba_unmultiplied(255, 255, 255, (150.0 * a) as u8),
        ),
    );
    painter.text(
        center,
        egui::Align2::CENTER_CENTER,
        cost.to_string(),
        FontId::proportional((diameter * 0.44).max(6.0)),
        Color32::from_rgba_unmultiplied(7, 16, 30, (255.0 * a) as u8),
    );
}

pub fn pill(ui: &mut egui::Ui, text: &str, color: Color32) {
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), FontId::proportional(10.5), color);
    let pad = Vec2::new(6.0, 3.0);
    let (rect, _) = ui.allocate_exact_size(galley.size() + pad * 2.0, egui::Sense::hover());
    ui.painter().rect_filled(
        rect,
        CornerRadius::same(6),
        Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 22),
    );
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        text,
        FontId::proportional(10.5),
        color,
    );
}

/// Paints the four corner wedges of a rounded rectangle with `color`, so an
/// image drawn inside `rect` looks clipped to the rounded shape.
pub fn round_corners(painter: &Painter, rect: Rect, radius: f32, color: Color32) {
    let r = radius
        .min(rect.width() * 0.5)
        .min(rect.height() * 0.5);
    if r <= 0.5 {
        return;
    }
    use std::f32::consts::{FRAC_PI_2, PI};
    const STEPS: usize = 5;
    let corners = [
        (
            rect.left_top(),
            Pos2::new(rect.left() + r, rect.top() + r),
            PI,
        ),
        (
            rect.right_top(),
            Pos2::new(rect.right() - r, rect.top() + r),
            PI + FRAC_PI_2,
        ),
        (
            rect.right_bottom(),
            Pos2::new(rect.right() - r, rect.bottom() - r),
            0.0,
        ),
        (
            rect.left_bottom(),
            Pos2::new(rect.left() + r, rect.bottom() - r),
            FRAC_PI_2,
        ),
    ];
    let mut mesh = egui::Mesh::default();
    for (corner, center, start) in corners {
        let base = mesh.vertices.len() as u32;
        mesh.colored_vertex(corner, color);
        for i in 0..=STEPS {
            let angle = start + (i as f32 / STEPS as f32) * FRAC_PI_2;
            mesh.colored_vertex(center + Vec2::new(angle.cos(), angle.sin()) * r, color);
        }
        for i in 0..STEPS {
            mesh.add_triangle(base, base + 1 + i as u32, base + 2 + i as u32);
        }
    }
    painter.add(egui::Shape::mesh(mesh));
}
