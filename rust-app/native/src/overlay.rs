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
    // Header chrome (level chips + close button) is opaque so it stays legible
    // over bright game scenes; the board area below keeps the chosen opacity.
    let header_h = 44.0;
    let header_bg = Color32::from_rgb(12, 17, 27);
    let header_rect = Rect::from_min_size(rect.min, Vec2::new(rect.width(), header_h));
    painter.rect_filled(header_rect, CornerRadius::same(12), header_bg);
    painter.rect_filled(
        Rect::from_min_max(
            Pos2::new(rect.left(), rect.top() + 12.0),
            Pos2::new(rect.right(), rect.top() + header_h),
        ),
        CornerRadius::same(0),
        header_bg,
    );
    painter.line_segment(
        [
            Pos2::new(rect.left() + 8.0, rect.top() + header_h),
            Pos2::new(rect.right() - 8.0, rect.top() + header_h),
        ],
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(214, 179, 106, 85)),
    );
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
    child.add_space(6.0);
    let hovered = board(&mut child, app);
    // Fit the overlay window to its content: no empty band below the board.
    let used_h = (child.min_rect().bottom() - rect.top()) + 6.0;
    let target_h = used_h.max(150.0);
    if (rect.height() - target_h).abs() > 0.5 {
        ui.ctx().send_viewport_cmd(egui::ViewportCommand::InnerSize(Vec2::new(
            rect.width(),
            target_h,
        )));
    }
    if let Some((index, cell_rect)) = hovered {
        tooltip(ui.ctx(), app, index, cell_rect, rect);
    }
}

fn header(ui: &mut Ui, app: &mut Shared) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        let (drag_rect, drag) = ui.allocate_exact_size(Vec2::new(13.0, 28.0), Sense::drag());
        let painter = ui.painter();
        for row in 0..4 {
            for col in 0..2 {
                painter.circle_filled(
                    drag_rect.left_top()
                        + Vec2::new(4.0 + col as f32 * 4.0, 6.0 + row as f32 * 4.0),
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
        let levels: Vec<(u8, String, String, String)> = app
            .comp()
            .levels
            .iter()
            .map(|level| {
                (
                    level.level,
                    level.level_up.trim().to_string(),
                    level.guide.trim().to_string(),
                    level.rerolls.trim().to_string(),
                )
            })
            .collect();
        let mut picked = None;
        for (index, (level, stage, guide, rerolls)) in levels.iter().enumerate() {
            let selected = index == current;
            let label = format!("Nv {level}");
            let font = FontId::proportional(9.5);
            let text_w = ui
                .painter()
                .layout_no_wrap(label.clone(), font.clone(), Color32::WHITE)
                .size()
                .x;
            // Two-line level button: level number above, level-up stage below,
            // so every stage is visible at a glance without switching tabs.
            let (rect, response) =
                ui.allocate_exact_size(Vec2::new(text_w + 13.0, 32.0), Sense::click());
            let wrap_w = (ui.max_rect().width() - 40.0).max(180.0);
            let response = if guide.is_empty() {
                response
            } else {
                let title = if stage.is_empty() {
                    format!("Nv {level}")
                } else {
                    format!("Nv {level} · Fase {stage}")
                };
                let meta = if rerolls.is_empty() {
                    String::new()
                } else {
                    format!("Rerolls {rerolls}")
                };
                let guide_txt = guide.clone();
                response.on_hover_ui(move |ui| {
                    ui.set_max_width(wrap_w);
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.label(RichText::new(title).size(9.5).color(TEXT).strong());
                    if !meta.is_empty() {
                        ui.label(RichText::new(meta).size(8.5).color(GOLD));
                    }
                    ui.add(
                        egui::Label::new(
                            RichText::new(guide_txt).size(8.5).color(TEXT_SOFT),
                        )
                        .wrap_mode(egui::TextWrapMode::Wrap),
                    );
                })
            };
            let hovered = response.hovered();
            if hovered {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            let painter = ui.painter();
            painter.rect_filled(
                rect,
                CornerRadius::same(6),
                if selected {
                    GOLD
                } else if hovered {
                    Color32::from_rgb(36, 46, 64)
                } else {
                    Color32::from_rgb(24, 31, 45)
                },
            );
            painter.rect_stroke(
                rect,
                CornerRadius::same(6),
                Stroke::new(
                    1.0,
                    if selected {
                        GOLD
                    } else {
                        Color32::from_rgba_unmultiplied(255, 255, 255, 22)
                    },
                ),
                StrokeKind::Inside,
            );
            painter.text(
                Pos2::new(rect.center().x, rect.top() + 11.0),
                Align2::CENTER_CENTER,
                label,
                font,
                if selected {
                    Color32::from_rgb(20, 15, 7)
                } else if hovered {
                    TEXT
                } else {
                    TEXT_SOFT
                },
            );
            painter.text(
                Pos2::new(rect.center().x, rect.top() + 23.5),
                Align2::CENTER_CENTER,
                if stage.is_empty() { "—" } else { stage.as_str() },
                FontId::proportional(8.0),
                if selected {
                    Color32::from_rgb(70, 52, 20)
                } else {
                    Color32::from_rgb(214, 179, 106)
                },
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
                egui::Button::new(RichText::new("×").size(13.0).color(TEXT).strong())
                    .fill(Color32::from_rgb(30, 38, 52))
                    .stroke(Stroke::new(1.0, Color32::from_rgb(104, 116, 140)))
                    .corner_radius(CornerRadius::same(6))
                    .min_size(Vec2::new(22.0, 22.0)),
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

    // Star badge at the top-left: identical badge to the builder board.
    let d = (rect.width() * 0.42).clamp(16.0, 26.0);
    let center = Pos2::new(
        rect.left() + 1.0 + d * 0.5,
        rect.top() + 1.0 + d * 0.5,
    );
    crate::builder::draw_star_badge(painter, center, d, unit.star);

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

    let width = 316.0f32;
    let mut x = if cell.center().x < window.center().x {
        cell.right() + 6.0
    } else {
        cell.left() - 6.0 - width
    };
    x = x.clamp(
        window.left() + 4.0,
        (window.right() - width - 4.0).max(window.left() + 4.0),
    );
    let mut y = cell.center().y - 70.0;
    y = y.clamp(
        window.top() + 4.0,
        (window.bottom() - 150.0).max(window.top() + 4.0),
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
                    let content_w = width - 12.0;
                    ui.set_max_width(content_w);
                    // Compact vertical rhythm so the whole card fits the overlay.
                    ui.spacing_mut().item_spacing.y = 1.0;

                    // Header: portrait, name and trait emblems. Cost is already
                    // shown by the cell colours and stars live on the board.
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
                            ui.spacing_mut().item_spacing.y = 2.0;
                            ui.label(RichText::new(&champ.name).size(12.0).color(TEXT).strong());
                            if !traits.is_empty() {
                                ui.horizontal_wrapped(|ui| {
                                    ui.spacing_mut().item_spacing = Vec2::new(3.0, 2.0);
                                    for (slug, name, kind) in &traits {
                                        let color = if kind == "class" { BLUE } else { VIOLET };
                                        trait_chip(ui, app, slug, name, color);
                                    }
                                });
                            }
                        });
                    });

                    if let Some(unlock) = champ
                        .unlock
                        .clone()
                        .map(|text| text.trim().to_string())
                        .filter(|text| !text.is_empty())
                    {
                        ui.add_space(2.0);
                        ui.add(
                            egui::Label::new(
                                RichText::new(format!("Desbloqueo: {unlock}"))
                                    .size(8.5)
                                    .color(GOLD),
                            )
                            .wrap_mode(egui::TextWrapMode::Wrap),
                        );
                    }

                    // Necesarios | Recomendados side by side (one row, two columns).
                    ui.add_space(3.0);
                    let gap = 8.0;
                    let col_w = (content_w - gap) / 2.0;
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::TOP), |ui| {
                        ui.spacing_mut().item_spacing.x = gap;
                        item_column(
                            ui,
                            app,
                            col_w,
                            "Necesarios",
                            &format!("{}/3", equipped.len()),
                            "Sin items definidos",
                            &equipped,
                        );
                        item_column(
                            ui,
                            app,
                            col_w,
                            "Recomendados",
                            "Genéricos",
                            "Sin recomendaciones",
                            &recommended,
                        );
                    });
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

/// One of the two tooltip columns: title row (title + hint) and its item rows.
fn item_column(
    ui: &mut Ui,
    app: &mut Shared,
    width: f32,
    title: &str,
    hint: &str,
    empty: &str,
    rows: &[(String, String)],
) {
    ui.allocate_ui_with_layout(
        Vec2::new(width, 0.0),
        egui::Layout::top_down(egui::Align::Min),
        |ui| {
            ui.set_width(width);
            ui.horizontal(|ui| {
                ui.label(RichText::new(title).size(8.0).color(MUTED_2).strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(hint).size(8.0).color(MUTED_2));
                });
            });
            if rows.is_empty() {
                ui.label(RichText::new(empty).size(9.0).color(MUTED_2));
            } else {
                for (slug, name) in rows {
                    item_row(ui, app, slug, name);
                }
            }
        },
    );
}

/// Component slugs needed to build an item (empty for artifacts, etc.).
fn recipe_components(app: &Shared, slug: &str) -> Vec<String> {
    let base = crate::data::item_base(slug);
    app.data
        .item(base)
        .map(|item| item.builds_from.clone())
        .unwrap_or_default()
}

/// Short label for items that have no recipe.
fn item_kind_label(app: &Shared, slug: &str) -> &'static str {
    let base = crate::data::item_base(slug);
    match app.data.item(base).map(|item| item.category.as_str()) {
        Some("artifact") => "Artefacto",
        Some("emblem") => "Emblema",
        Some("component") => "Componente",
        _ => "",
    }
}

/// Shortens `text` with a trailing dot until it fits `max_width`.
fn fit_text(painter: &egui::Painter, text: &str, font: FontId, max_width: f32) -> String {
    if max_width <= 0.0 {
        return String::new();
    }
    let width = |value: &str| {
        painter
            .layout_no_wrap(value.to_string(), font.clone(), Color32::WHITE)
            .size()
            .x
    };
    if width(text) <= max_width {
        return text.to_string();
    }
    let mut out = String::new();
    for ch in text.chars() {
        let mut candidate = out.clone();
        candidate.push(ch);
        candidate.push('.');
        if width(&candidate) > max_width {
            break;
        }
        out.push(ch);
    }
    out.push('.');
    out
}

/// Item row: [icon] Name ............ [component icon] + [component icon]
/// The recipe is drawn with the real component images (artifacts/emblems
/// without recipe show a small category label instead).
fn item_row(ui: &mut Ui, app: &mut Shared, slug: &str, name: &str) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 17.0), Sense::hover());
    let painter = ui.painter();
    let base = crate::data::item_base(slug);
    let radiant = crate::data::is_radiant_item(slug);
    let item_icon = Rect::from_min_size(rect.left_center() + Vec2::new(0.0, -7.0), Vec2::splat(14.0));
    if let Some(texture) = app.assets.item(ui.ctx(), base) {
        painter.image(
            texture.id(),
            item_icon,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
    } else {
        painter.rect_filled(item_icon, CornerRadius::same(2), PANEL_3);
    }
    if radiant {
        painter.rect_stroke(
            item_icon,
            CornerRadius::same(2),
            Stroke::new(1.0, GOLD_BRIGHT),
            StrokeKind::Inside,
        );
    }

    let components = recipe_components(app, slug);
    let parts: Vec<String> = components.iter().take(3).cloned().collect();
    let comp_size = 13.0;
    let plus_w = 7.0;
    let plus_gap = 1.0;
    let n = parts.len() as f32;
    let recipe_w = if n > 0.0 {
        n * comp_size + (n - 1.0) * (plus_w + plus_gap * 2.0)
    } else {
        0.0
    };
    let recipe_space = if recipe_w > 0.0 { recipe_w + 5.0 } else { 1.0 };
    let text_left = rect.left() + 18.0;
    let text_right = rect.right() - recipe_space;
    let name_font = FontId::proportional(9.0);
    let name_text = fit_text(
        painter,
        name,
        name_font.clone(),
        (text_right - text_left).max(0.0),
    );
    painter.text(
        Pos2::new(text_left, rect.center().y),
        Align2::LEFT_CENTER,
        name_text,
        name_font,
        if radiant { GOLD_BRIGHT } else { TEXT_SOFT },
    );

    if !parts.is_empty() {
        let mut cx = rect.right() - recipe_w;
        let cy = rect.center().y;
        for (i, component) in parts.iter().enumerate() {
            let cr = Rect::from_min_size(
                Pos2::new(cx, cy - comp_size * 0.5),
                Vec2::splat(comp_size),
            );
            if let Some(texture) = app.assets.item(ui.ctx(), component) {
                painter.image(
                    texture.id(),
                    cr,
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                    Color32::WHITE,
                );
            } else {
                painter.rect_filled(cr, CornerRadius::same(2), PANEL_3);
            }
            cx += comp_size;
            if i + 1 < parts.len() {
                painter.text(
                    Pos2::new(cx + plus_gap + plus_w * 0.5, cy),
                    Align2::CENTER_CENTER,
                    "+",
                    FontId::proportional(9.0),
                    MUTED,
                );
                cx += plus_w + plus_gap * 2.0;
            }
        }
    } else {
        let label = item_kind_label(app, slug);
        if !label.is_empty() {
            painter.text(
                rect.right_center() + Vec2::new(-1.0, 0.0),
                Align2::RIGHT_CENTER,
                label,
                FontId::proportional(7.5),
                MUTED_2,
            );
        }
    }
}

fn fade(color: Color32, factor: f32) -> Color32 {
    let a = (color.a() as f32 * factor.clamp(0.0, 1.0)).round() as u8;
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), a)
}
