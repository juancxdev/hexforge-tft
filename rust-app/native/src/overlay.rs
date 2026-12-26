#![allow(deprecated)]
use crate::app::Shared;
use crate::theme::*;
use egui::{
    Align2, Color32, CornerRadius, FontId, Margin, Pos2, Rect, RichText, Sense, Stroke, StrokeKind,
    Ui, Vec2,
};

pub fn draw(ui: &mut Ui, app: &mut Shared) {
    if ui.ctx().input(|i| i.viewport().close_requested()) {
        app.overlay_open = false;
        return;
    }
    if app.state.comps.is_empty() {
        return;
    }

    let rect = ui.max_rect();
    let alpha = app.state.settings.overlay_alpha.clamp(0.0, 1.0);
    let bg = Color32::from_rgba_unmultiplied(8, 11, 19, (alpha * 255.0).round() as u8);

    let painter = ui.painter().clone();
    painter.rect_filled(rect, CornerRadius::same(12), bg);
    painter.rect_stroke(
        rect,
        CornerRadius::same(12),
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(214, 179, 106, 70)),
        StrokeKind::Inside,
    );
    painter.line_segment(
        [
            Pos2::new(rect.left() + rect.width() * 0.18, rect.top() + 0.5),
            Pos2::new(rect.right() - rect.width() * 0.18, rect.top() + 0.5),
        ],
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(243, 217, 154, 110)),
    );

    let content = rect.shrink2(Vec2::new(8.0, 6.0));
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(content)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );

    header(&mut child, app);
    child.add_space(3.0);
    let hovered = board(&mut child, app);
    if let Some((index, cell_rect)) = hovered {
        tooltip(ui.ctx(), app, index, cell_rect, rect);
    }
}

fn header(ui: &mut Ui, app: &mut Shared) {
    ui.horizontal(|ui| {
        let (drag_rect, drag) = ui.allocate_exact_size(Vec2::new(13.0, 22.0), Sense::drag());
        let painter = ui.painter();
        for row in 0..4 {
            for col in 0..2 {
                painter.circle_filled(
                    drag_rect.left_top()
                        + Vec2::new(4.0 + col as f32 * 4.0, 4.0 + row as f32 * 4.0),
                    0.8,
                    MUTED,
                );
            }
        }
        if drag.drag_started() {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }
        if drag.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
        }

        let current = app.overlay_level_index();
        let levels: Vec<u8> = app.comp().levels.iter().map(|level| level.level).collect();
        let mut picked = None;
        for (index, level) in levels.iter().enumerate() {
            let selected = index == current;
            let response = ui.add(
                egui::Button::new(
                    RichText::new(format!("Nv {level}"))
                        .size(9.5)
                        .color(if selected {
                            Color32::from_rgb(20, 15, 7)
                        } else {
                            MUTED
                        })
                        .strong(),
                )
                .fill(if selected { GOLD } else { Color32::TRANSPARENT })
                .stroke(Stroke::new(
                    1.0,
                    if selected { GOLD } else { Color32::TRANSPARENT },
                ))
                .corner_radius(CornerRadius::same(5))
                .min_size(Vec2::new(0.0, 20.0)),
            );
            if response.clicked() {
                picked = Some(index);
            }
        }
        if let Some(index) = picked {
            app.set_overlay_level_index(index);
        }

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let close = ui.add(
                egui::Button::new(RichText::new("×").size(12.0).color(MUTED))
                    .fill(Color32::TRANSPARENT)
                    .stroke(Stroke::new(
                        1.0,
                        Color32::from_rgba_unmultiplied(255, 255, 255, 22),
                    ))
                    .corner_radius(CornerRadius::same(5))
                    .min_size(Vec2::new(20.0, 20.0)),
            );
            if close.clicked() {
                app.overlay_open = false;
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
        });
    });
}

fn board(ui: &mut Ui, app: &mut Shared) -> Option<(usize, Rect)> {
    let level_index = app.overlay_level_index();
    let Some(comp_index) = app.state.comp_index(&app.comp().id) else {
        return None;
    };
    let units: Vec<Option<crate::model::Unit>> =
        app.state.comps[comp_index].levels[level_index].board.clone();

    let gap = 2.0;
    let avail = ui.available_width();
    let mut grid = crate::hex::HexGrid::new(avail - 6.0, gap, 0.89, 41.0);
    let wrap_w = grid.width() + 6.0;
    let wrap_h = grid.height() + 10.0;
    let (area, _) = ui.allocate_exact_size(Vec2::new(avail, wrap_h), Sense::hover());
    let wrap = Rect::from_min_size(
        Pos2::new(area.center().x - wrap_w * 0.5, area.top()),
        Vec2::new(wrap_w, wrap_h),
    );
    grid.place(area.center().x, area.top() + 5.0);

    {
        let painter = ui.painter();
        painter.rect_filled(
            wrap,
            CornerRadius::same(8),
            Color32::from_rgba_unmultiplied(3, 6, 12, 165),
        );
        painter.rect_stroke(
            wrap,
            CornerRadius::same(8),
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 22)),
            StrokeKind::Inside,
        );
        painter.circle_filled(
            wrap.center(),
            wrap.width() * 0.48,
            Color32::from_rgba_unmultiplied(72, 102, 164, 14),
        );
    }

    // Hit-test first so the hovered cell can be drawn last (and bigger).
    let mut hovered = None;
    for index in 0..crate::model::BOARD_SIZE {
        let rect = grid.rect(index);
        let response = ui.interact(rect, ui.scope_id().with(("ov_cell", index)), Sense::hover());
        if response.hovered() {
            hovered = Some((index, rect));
        }
    }

    for index in 0..crate::model::BOARD_SIZE {
        if let Some((current, _)) = hovered {
            if current == index {
                continue;
            }
        }
        draw_cell(
            app,
            ui,
            grid.rect(index),
            units[index].as_ref(),
            0.82,
            false,
        );
    }
    if let Some((index, rect)) = hovered {
        let grown = Rect::from_center_size(rect.center(), rect.size() * 1.08);
        draw_cell(app, ui, grown, units[index].as_ref(), 1.0, true);
    }

    if units.iter().all(|unit| unit.is_none()) {
        ui.painter().text(
            wrap.center(),
            Align2::CENTER_CENTER,
            "Etapa vacía",
            FontId::proportional(9.5),
            MUTED,
        );
    }

    hovered
}

fn draw_cell(
    app: &mut Shared,
    ui: &Ui,
    rect: Rect,
    unit: Option<&crate::model::Unit>,
    opacity: f32,
    hovered: bool,
) {
    let painter = ui.painter();
    let Some(unit) = unit else {
        crate::hex::fill(
            painter,
            rect,
            if hovered {
                alpha(GOLD, 40)
            } else {
                HEX_EMPTY_FILL_TOP
            },
        );
        crate::hex::stroke(
            painter,
            rect,
            Stroke::new(
                1.0,
                if hovered {
                    alpha(GOLD, 160)
                } else {
                    HEX_EMPTY_LINE
                },
            ),
        );
        return;
    };

    let champ = app.data.champion(&unit.champion_slug);
    let cost = champ.map(|c| c.cost).unwrap_or(0);
    let color = cost_color(cost);
    let top = fade(crate::hex::mix(color, Color32::WHITE, 0.15), opacity);
    let bottom = fade(crate::hex::mix(color, Color32::BLACK, 0.66), opacity);
    crate::hex::gradient(painter, rect, top, bottom);

    let img = Rect::from_min_max(
        Pos2::new(
            rect.left() + rect.width() * 0.03,
            rect.top() + rect.height() * 0.03,
        ),
        Pos2::new(
            rect.right() - rect.width() * 0.03,
            rect.bottom() - rect.height() * 0.09,
        ),
    );
    let tint = Color32::from_white_alpha((255.0 * opacity) as u8);
    if let Some(texture) = app.assets.champion(ui.ctx(), &unit.champion_slug) {
        crate::hex::image(painter, texture.id(), img, 1.0, tint);
    }

    let stroke_color = if hovered {
        GOLD
    } else {
        fade(crate::hex::mix(color, Color32::WHITE, 0.25), opacity)
    };
    crate::hex::stroke(
        painter,
        rect,
        Stroke::new(if hovered { 1.6 } else { 1.0 }, stroke_color),
    );

    // Cost circle, top-left 3%.
    let d = 11.0;
    let center = Pos2::new(
        rect.left() + rect.width() * 0.03 + d * 0.5,
        rect.top() + rect.height() * 0.03 + d * 0.5,
    );
    draw_cost_circle_alpha(painter, center, d, cost, opacity);

    // Stars, top 5%.
    draw_stars(
        painter,
        rect.center().x,
        rect.top() + rect.height() * 0.05 + 2.5,
        unit.star,
        Color32::from_rgba_unmultiplied(255, 233, 168, (255.0 * opacity) as u8),
    );

    // Items, right-aligned at the bottom (CSS .ov-items-row).
    if !unit.items.is_empty() {
        let icon = 10.0 * rect.width() / 41.0;
        let gap = 1.0;
        let n = unit.items.len().min(3) as f32;
        let total = n * icon + (n - 1.0) * gap;
        let right = rect.left() + rect.width() * 0.94;
        let bottom = rect.bottom() - rect.height() * 0.04;
        let mut x = right - total;
        for slug in unit.items.iter().take(3) {
            let icon_rect = Rect::from_min_size(Pos2::new(x, bottom - icon), Vec2::splat(icon));
            let base = crate::data::item_base(slug);
            let radiant = crate::data::is_radiant_item(slug);
            if let Some(texture) = app.assets.item(ui.ctx(), base) {
                let color = if radiant {
                    Color32::from_rgba_unmultiplied(255, 244, 214, (255.0 * opacity) as u8)
                } else {
                    tint
                };
                painter.image(
                    texture.id(),
                    icon_rect,
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                    color,
                );
            }
            if radiant {
                painter.rect_stroke(
                    icon_rect,
                    CornerRadius::same(2),
                    Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 216, 120, (230.0 * opacity) as u8)),
                    StrokeKind::Inside,
                );
            }
            x += icon + gap;
        }
    }
}

fn tooltip(ctx: &egui::Context, app: &mut Shared, index: usize, cell: Rect, window: Rect) {
    let level_index = app.overlay_level_index();
    let Some(comp_index) = app.state.comp_index(&app.comp().id) else {
        return;
    };
    let Some(unit) = app.state.comps[comp_index].levels[level_index].board[index].clone() else {
        return;
    };
    let Some(champ) = app.data.champion(&unit.champion_slug).cloned() else {
        return;
    };
    let recommended: Vec<(String, String)> = champ
        .recommended
        .iter()
        .filter_map(|slug| {
            app.data
                .item(slug)
                .map(|i| (i.slug.clone(), i.name.clone()))
        })
        .collect();
    let equipped: Vec<(String, String)> = unit
        .items
        .iter()
        .map(|slug| (slug.clone(), app.data.item_label(slug)))
        .collect();
    let traits: Vec<(String, String, String)> = champ
        .traits
        .iter()
        .filter_map(|slug| {
            app.data
                .trait_by_slug(slug)
                .map(|t| (t.slug.clone(), t.name.clone(), t.kind.clone()))
        })
        .collect();

    let width = 220.0f32;
    let mut x = if cell.center().x < window.center().x {
        cell.right() + 6.0
    } else {
        cell.left() - 6.0 - width
    };
    x = x.clamp(
        window.left() + 4.0,
        (window.right() - width - 4.0).max(window.left() + 4.0),
    );
    let mut y = cell.center().y - 105.0;
    y = y.clamp(
        window.top() + 4.0,
        (window.bottom() - 210.0).max(window.top() + 4.0),
    );

    egui::Area::new(egui::Id::new("overlay_tooltip"))
        .fixed_pos(Pos2::new(x, y))
        .order(egui::Order::Tooltip)
        .interactable(false)
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(Color32::from_rgba_unmultiplied(9, 13, 22, 248))
                .stroke(Stroke::new(
                    1.0,
                    Color32::from_rgba_unmultiplied(214, 179, 106, 90),
                ))
                .corner_radius(CornerRadius::same(9))
                .inner_margin(Margin::same(6))
                .show(ui, |ui| {
                    ui.set_max_width(width - 12.0);

                    ui.horizontal(|ui| {
                        let portrait = Rect::from_min_size(ui.cursor().min, Vec2::splat(34.0));
                        ui.allocate_space(Vec2::splat(34.0));
                        let painter = ui.painter();
                        painter.rect_filled(
                            portrait,
                            CornerRadius::same(6),
                            cost_color(champ.cost),
                        );
                        if let Some(texture) = app.assets.champion(ui.ctx(), &champ.slug) {
                            painter.image(
                                texture.id(),
                                portrait.shrink(2.0),
                                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                                Color32::WHITE,
                            );
                        }
                        ui.add_space(4.0);
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 1.0;
                            ui.label(RichText::new(&champ.name).size(12.0).color(TEXT).strong());
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 3.0;
                                ui.label(
                                    RichText::new(format!("{}g", champ.cost))
                                        .size(9.0)
                                        .color(MUTED),
                                );
                                let (stars_rect, _) =
                                    ui.allocate_exact_size(Vec2::new(22.0, 9.0), Sense::hover());
                                draw_stars(
                                    &ui.painter(),
                                    stars_rect.center().x,
                                    stars_rect.center().y,
                                    unit.star,
                                    GOLD_BRIGHT,
                                );
                            });
                        });
                    });

                    if !traits.is_empty() {
                        ui.add_space(1.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(3.0, 2.0);
                            for (slug, name, kind) in &traits {
                                let color = if kind == "class" { BLUE } else { VIOLET };
                                trait_chip(ui, app, slug, name, color);
                            }
                        });
                    }

                    section_label(ui, "Necesarios", &format!("{}/3", equipped.len()));
                    if equipped.is_empty() {
                        ui.label(
                            RichText::new("Sin items definidos")
                                .size(9.0)
                                .color(MUTED_2),
                        );
                    } else {
                        for (slug, name) in &equipped {
                            item_row(ui, app, slug, name, true);
                        }
                    }

                    section_label(ui, "Recomendados", "Genéricos");
                    if recommended.is_empty() {
                        ui.label(
                            RichText::new("Sin recomendaciones")
                                .size(9.0)
                                .color(MUTED_2),
                        );
                    } else {
                        for (slug, name) in &recommended {
                            let is_equipped = unit
                                .items
                                .iter()
                                .any(|s| crate::data::item_base(s) == slug.as_str());
                            item_row(ui, app, slug, name, is_equipped);
                        }
                    }
                });
        });
}

fn trait_chip(ui: &mut Ui, app: &mut Shared, slug: &str, name: &str, color: Color32) {
    let font = FontId::proportional(8.5);
    let galley = ui
        .painter()
        .layout_no_wrap(name.to_string(), font.clone(), color);
    let width = galley.size().x + 19.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 15.0), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(
        rect,
        CornerRadius::same(4),
        Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 22),
    );
    if let Some(texture) = app.assets.trait_icon(ui.ctx(), slug) {
        painter.image(
            texture.id(),
            Rect::from_min_size(rect.left_center() + Vec2::new(2.0, -5.5), Vec2::splat(11.0)),
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
    }
    painter.text(
        rect.left_center() + Vec2::new(15.0, 0.0),
        Align2::LEFT_CENTER,
        name,
        font,
        color,
    );
}

fn section_label(ui: &mut Ui, title: &str, hint: &str) {
    ui.add_space(3.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new(title).size(8.0).color(MUTED_2).strong());
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(RichText::new(hint).size(8.0).color(MUTED_2));
        });
    });
}

fn item_row(ui: &mut Ui, app: &mut Shared, slug: &str, name: &str, equipped: bool) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 14.0), Sense::hover());
    let painter = ui.painter();
    let base = crate::data::item_base(slug);
    let radiant = crate::data::is_radiant_item(slug);
    if let Some(texture) = app.assets.item(ui.ctx(), base) {
        painter.image(
            texture.id(),
            Rect::from_min_size(rect.left_center() + Vec2::new(0.0, -6.5), Vec2::splat(13.0)),
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
    }
    if radiant {
        painter.rect_stroke(
            Rect::from_min_size(rect.left_center() + Vec2::new(0.0, -6.5), Vec2::splat(13.0)),
            CornerRadius::same(2),
            Stroke::new(1.0, GOLD_BRIGHT),
            StrokeKind::Inside,
        );
    }
    painter.text(
        rect.left_center() + Vec2::new(17.0, 0.0),
        Align2::LEFT_CENTER,
        name,
        FontId::proportional(9.0),
        if radiant { GOLD_BRIGHT } else { TEXT_SOFT },
    );
    if equipped {
        painter.text(
            rect.right_center() + Vec2::new(-2.0, 0.0),
            Align2::RIGHT_CENTER,
            "OK",
            FontId::proportional(7.5),
            GREEN,
        );
    }
}

fn fade(color: Color32, factor: f32) -> Color32 {
    let a = (color.a() as f32 * factor.clamp(0.0, 1.0)).round() as u8;
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), a)
}
