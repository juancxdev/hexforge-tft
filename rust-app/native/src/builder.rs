#![allow(deprecated)]
use crate::app::{Drag, PickerMode, Shared};
use crate::model::{self, StageId};
use crate::synergy;
use crate::theme::*;
use egui::{
    Align2, Color32, CornerRadius, FontId, Frame, Margin, Pos2, Rect, Response, RichText, Sense,
    Stroke, StrokeKind, Ui, Vec2,
};
use std::time::Duration;

pub fn draw(app: &mut Shared, ui: &mut egui::Ui) {
    let ctx = ui.ctx().clone();
    shortcuts(app, &ctx);
    top_bar(app, ui);
    overlay_settings(app, ui);
    left_panel(app, ui);
    right_panel(app, ui);
    central_panel(app, ui);
    drag_ghost(app, &ctx);
    if ctx.input(|i| i.pointer.any_released()) {
        app.finish_drag();
    }
    toast(app, &ctx);
    app.save_if_due();
    if app.dirty {
        ctx.request_repaint_after(Duration::from_millis(500));
    }
    if app.toast.is_some() {
        ctx.request_repaint_after(Duration::from_millis(600));
    }
}

// ---------------------------------------------------------------- shortcuts

fn shortcuts(app: &mut Shared, ctx: &egui::Context) {
    if ctx.egui_wants_keyboard_input() {
        return;
    }
    if ctx.input(|i| i.key_pressed(egui::Key::Num1)) {
        app.set_stage(StageId::Early);
    }
    if ctx.input(|i| i.key_pressed(egui::Key::Num2)) {
        app.set_stage(StageId::Mid);
    }
    if ctx.input(|i| i.key_pressed(egui::Key::Num3)) {
        app.set_stage(StageId::Late);
    }
    if ctx.input(|i| i.key_pressed(egui::Key::Delete)) {
        if let Some(index) = app.selected {
            app.remove_unit(index);
        }
    }
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        app.selected = None;
    }
}

// ---------------------------------------------------------------- top bar

fn top_bar(app: &mut Shared, ui: &mut Ui) {
    egui::Panel::top("top").exact_size(56.0)
        .frame(
            Frame::new()
                .fill(BG_2)
                .inner_margin(Margin::symmetric(14, 10)),
        )
        .show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                ui.label(
                    RichText::new("HEXFORGE")
                        .font(FontId::proportional(19.0))
                        .color(GOLD)
                        .strong(),
                );
                ui.label(RichText::new("TFT · Set 19").size(10.5).color(MUTED));
                ui.add_space(16.0);

                let names: Vec<String> = app.state.comps.iter().map(|c| c.name.clone()).collect();
                let mut chosen = app.active;
                egui::ComboBox::from_id_salt("comp_combo")
                    .width(210.0)
                    .selected_text(names.get(app.active).cloned().unwrap_or_default())
                    .show_ui(ui, |ui| {
                        for (index, name) in names.iter().enumerate() {
                            if ui
                                .selectable_label(index == app.active, name)
                                .clicked()
                            {
                                chosen = index;
                            }
                        }
                    });
                if chosen != app.active {
                    app.select_comp(chosen);
                }

                let mut name = app.comp().name.clone();
                let response = ui.add(
                    egui::TextEdit::singleline(&mut name)
                        .desired_width(210.0)
                        .hint_text("Nombre de la composición"),
                );
                if response.changed() {
                    app.comp_mut().name = name;
                    app.mark_dirty();
                }

                ui.add_space(10.0);
                let status = if app.dirty {
                    RichText::new("Guardando…").size(10.5).color(GOLD)
                } else {
                    RichText::new("Guardado").size(10.5).color(MUTED)
                };
                ui.label(status);

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if gold_button(ui, "Overlay").clicked() {
                        app.overlay_open = !app.overlay_open;
                    }
                    if ghost_button(ui, "Exportar").clicked() {
                        export(app);
                    }
                    if ghost_button(ui, "Importar").clicked() {
                        import(app);
                    }
                    if ghost_button(ui, "Ajustes").clicked() {
                        app.overlay_settings = !app.overlay_settings;
                    }
                });
            });
        });
}

fn export(app: &mut Shared) {
    match model::export(&app.state) {
        Ok(path) => app.toast(format!("Exportado a {}", path.display()), false),
        Err(error) => app.toast(format!("No se pudo exportar: {error}"), true),
    }
}

fn import(app: &mut Shared) {
    match model::import_default() {
        Ok(mut imported) => {
            imported.normalize(app.data);
            for comp in imported.comps {
                if let Some(index) = app.state.comps.iter().position(|c| c.id == comp.id) {
                    app.state.comps[index] = comp;
                } else {
                    app.state.comps.push(comp);
                }
            }
            app.state.normalize(app.data);
            app.active = app.active.min(app.state.comps.len() - 1);
            app.selected = None;
            app.mark_dirty();
            app.toast(
                format!("Importado desde {}", model::export_path().display()),
                false,
            );
        }
        Err(error) => app.toast(error, true),
    }
}

fn overlay_settings(app: &mut Shared, ui: &mut Ui) {
    if !app.overlay_settings {
        return;
    }
    egui::Panel::top("overlay_settings")
        .frame(
            Frame::new()
                .fill(PANEL_2)
                .inner_margin(Margin::symmetric(14, 7)),
        )
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Ajustes del overlay").size(11.5).color(MUTED));
                ui.add_space(8.0);

                ui.label(RichText::new("Opacidad").size(11.0).color(TEXT_SOFT));
                let mut alpha = app.state.settings.overlay_alpha;
                if ui
                    .add(
                        egui::Slider::new(&mut alpha, 0.25..=1.0)
                            .show_value(false)
                            .fixed_decimals(2),
                    )
                    .changed()
                {
                    app.state.settings.overlay_alpha = alpha;
                    app.mark_dirty();
                }
                ui.label(
                    RichText::new(format!("{}%", (alpha * 100.0).round()))
                        .size(11.0)
                        .color(GOLD_BRIGHT),
                );

                ui.add_space(12.0);
                ui.label(RichText::new("Escala").size(11.0).color(TEXT_SOFT));
                let mut scale = app.state.settings.overlay_scale;
                if ui
                    .add(egui::Slider::new(&mut scale, 0.75..=1.5).show_value(false))
                    .changed()
                {
                    app.state.settings.overlay_scale = scale;
                    app.mark_dirty();
                }
                ui.label(
                    RichText::new(format!("{}%", (scale * 100.0).round()))
                        .size(11.0)
                        .color(GOLD_BRIGHT),
                );

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ghost_button(ui, "Cerrar ajustes").clicked() {
                        app.overlay_settings = false;
                    }
                });
            });
        });
}

// ---------------------------------------------------------------- library

fn left_panel(app: &mut Shared, ui: &mut Ui) {
    egui::Panel::left("library")
        .exact_size(252.0)
        .resizable(false)
        .frame(
            Frame::new()
                .fill(BG_2)
                .inner_margin(Margin::symmetric(10, 12)),
        )
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("BIBLIOTECA").size(9.5).color(MUTED_2).strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!("{}", app.state.comps.len()))
                            .size(10.0)
                            .color(MUTED),
                    );
                });
            });
            ui.add_space(6.0);
            ui.add(
                egui::TextEdit::singleline(&mut app.lib_search)
                    .hint_text("Buscar composición")
                    .desired_width(f32::INFINITY),
            );
            ui.add_space(8.0);

            let query = app.lib_search.trim().to_lowercase();
            let indices: Vec<usize> = app
                .state
                .comps
                .iter()
                .enumerate()
                .filter(|(_, comp)| {
                    query.is_empty()
                        || comp.name.to_lowercase().contains(&query)
                        || comp.notes.to_lowercase().contains(&query)
                })
                .map(|(index, _)| index)
                .collect();

            let list_height = (ui.available_height() - 96.0).max(120.0);
            egui::ScrollArea::vertical()
                .id_salt("library_scroll")
                .max_height(list_height)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if indices.is_empty() {
                        ui.label(RichText::new("Sin resultados").size(11.0).color(MUTED));
                    }
                    for index in indices {
                        comp_card(app, ui, index);
                        ui.add_space(5.0);
                    }
                });

            ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                if ghost_button(ui, "Eliminar composición").clicked() {
                    app.delete_comp();
                }
                if ghost_button(ui, "Duplicar").clicked() {
                    app.duplicate_comp();
                }
                if gold_button(ui, "Nueva composición").clicked() {
                    app.new_comp();
                }
            });
        });
}

fn comp_card(app: &mut Shared, ui: &mut Ui, index: usize) {
    let comp = &app.state.comps[index];
    let name = comp.name.clone();
    let early = comp.stages.early.filled();
    let mid = comp.stages.mid.filled();
    let late = comp.stages.late.filled();
    let is_active = index == app.active;

    let height = 56.0;
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::click());
    let painter = ui.painter();
    painter.rect_filled(
        rect,
        CornerRadius::same(9),
        if is_active { PANEL_3 } else { PANEL },
    );
    painter.rect_stroke(
        rect,
        CornerRadius::same(9),
        Stroke::new(
            1.0,
            if is_active { alpha(GOLD, 110) } else { line(16) },
        ),
        StrokeKind::Inside,
    );
    let clip = ui.painter().with_clip_rect(rect.shrink(6.0));
    clip.text(
        rect.left_top() + Vec2::new(9.0, 8.0),
        Align2::LEFT_TOP,
        clip_text(&name, 26),
        FontId::proportional(12.5),
        if is_active { TEXT } else { TEXT_SOFT },
    );
    clip.text(
        rect.left_bottom() + Vec2::new(9.0, -8.0),
        Align2::LEFT_BOTTOM,
        format!("{early} · {mid} · {late} unidades"),
        FontId::proportional(10.0),
        MUTED,
    );

    // stage dots
    let colors = [BLUE, GOLD, VIOLET];
    let counts = [early, mid, late];
    let mut x = rect.right() - 12.0;
    for (color, count) in colors.iter().zip(counts.iter()).rev() {
        let c = if *count > 0 { *color } else { MUTED_2 };
        ui.painter()
            .circle_filled(Pos2::new(x, rect.center().y), 2.6, c);
        x -= 8.0;
    }

    if response.clicked() {
        app.select_comp(index);
    }
}

// ---------------------------------------------------------------- right panel

fn right_panel(app: &mut Shared, ui: &mut Ui) {
    egui::Panel::right("right")
        .exact_size(336.0)
        .resizable(false)
        .frame(
            Frame::new()
                .fill(BG_2)
                .inner_margin(Margin::symmetric(10, 12)),
        )
        .show(ui, |ui| {
            let units = app.stage_ref().filled();
            ui.horizontal(|ui| {
                ui.label(RichText::new("SINERGIAS").size(9.5).color(MUTED_2).strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!("{units} unidades"))
                            .size(10.0)
                            .color(if units > 10 { RED } else { MUTED }),
                    );
                });
            });
            ui.add_space(4.0);

            let rows: Vec<RowView> = {
                let board = &app.stage_ref().board;
                synergy::compute(app.data, board)
                    .into_iter()
                    .map(|row| RowView {
                        slug: row.tr.slug.clone(),
                        name: row.tr.name.clone(),
                        description: row.tr.description.clone(),
                        kind: row.tr.kind.clone(),
                        count: row.count,
                        active: row.active,
                        tier: synergy::row_tier(&row).to_string(),
                        breakpoints: row.breakpoints.clone(),
                        active_needed: row.active_needed,
                        effect: row
                            .active_bonus
                            .map(|b| b.effect.clone())
                            .or_else(|| {
                                row.next.map(|next| {
                                    format!(
                                        "Falta {} para {}",
                                        next.needed.saturating_sub(row.count),
                                        next.needed
                                    )
                                })
                            })
                            .unwrap_or_default(),
                    })
                    .collect()
            };

            egui::ScrollArea::vertical()
                .id_salt("synergy_scroll")
                .max_height(300.0)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if rows.is_empty() {
                        ui.add_space(10.0);
                        ui.label(
                            RichText::new(
                                "Coloca campeones en el tablero para ver las sinergias activas.",
                            )
                            .size(11.0)
                            .color(MUTED),
                        );
                    }
                    for row in rows {
                        synergy_row(app, ui, row);
                        ui.add_space(4.0);
                    }
                });

            ui.add_space(6.0);
            ui.separator();
            ui.add_space(6.0);
            inspector(app, ui);
        });
}

struct RowView {
    slug: String,
    name: String,
    description: String,
    kind: String,
    count: u32,
    active: bool,
    tier: String,
    breakpoints: Vec<u32>,
    active_needed: u32,
    effect: String,
}

fn synergy_row(app: &mut Shared, ui: &mut Ui, row: RowView) {
    let expanded = app.expanded_trait.as_deref() == Some(row.slug.as_str());
    let height = if expanded { 44.0 + 74.0 } else { 44.0 };
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::click());

    let tier = tier_color(&row.tier);
    let painter = ui.painter();
    painter.rect_filled(
        rect,
        CornerRadius::same(8),
        if expanded { PANEL_2 } else { PANEL },
    );
    painter.rect_stroke(
        rect,
        CornerRadius::same(8),
        Stroke::new(1.0, if expanded { line(30) } else { line(12) }),
        StrokeKind::Inside,
    );
    // tier accent on the left
    painter.rect_filled(
        Rect::from_min_size(rect.left_top(), Vec2::new(2.5, rect.height())),
        CornerRadius::same(1),
        if row.active { tier } else { MUTED_2 },
    );

    if let Some(texture) = app.assets.trait_icon(ui.ctx(), &row.slug) {
        let icon_rect = Rect::from_min_size(rect.left_top() + Vec2::new(8.0, 8.0), Vec2::splat(26.0));
        painter.image(
            texture.id(),
            icon_rect,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            if row.active {
                Color32::WHITE
            } else {
                Color32::from_white_alpha(120)
            },
        );
        painter.text(
            Pos2::new(icon_rect.center().x, icon_rect.bottom() + 1.0),
            Align2::CENTER_TOP,
            if row.count > 0 {
                format!("{}", row.count)
            } else {
                String::new()
            },
            FontId::proportional(9.5),
            tier,
        );
    }

    let text_x = rect.left() + 42.0;
    painter.text(
        Pos2::new(text_x, rect.top() + 5.0),
        Align2::LEFT_TOP,
        &row.name,
        FontId::proportional(12.0),
        if row.active { TEXT } else { MUTED },
    );
    painter.text(
        Pos2::new(rect.right() - 8.0, rect.top() + 6.0),
        Align2::RIGHT_TOP,
        tier_label(&row.tier),
        FontId::proportional(9.5),
        tier,
    );

    // breakpoints
    let mut x = text_x;
    for (index, needed) in row.breakpoints.iter().enumerate() {
        if index > 0 {
            painter.text(
                Pos2::new(x, rect.top() + 22.0),
                Align2::LEFT_TOP,
                "·",
                FontId::proportional(9.5),
                MUTED_2,
            );
            x += 7.0;
        }
        let reached = row.count >= *needed;
        let color = if reached { tier } else { MUTED_2 };
        painter.text(
            Pos2::new(x, rect.top() + 22.0),
            Align2::LEFT_TOP,
            needed.to_string(),
            FontId::proportional(9.5),
            color,
        );
        x += if *needed >= 10 { 13.0 } else { 8.0 };
    }
    let effect_x = x + 8.0;
    let clipped = painter.with_clip_rect(Rect::from_min_max(
        Pos2::new(effect_x, rect.top() + 21.0),
        Pos2::new(rect.right() - 6.0, rect.top() + 36.0),
    ));
    clipped.text(
        Pos2::new(effect_x, rect.top() + 22.0),
        Align2::LEFT_TOP,
        &row.effect,
        FontId::proportional(9.5),
        MUTED,
    );

    if expanded {
        painter.text(
            Pos2::new(text_x, rect.top() + 44.0),
            Align2::LEFT_TOP,
            &row.description,
            FontId::proportional(10.0),
            TEXT_SOFT,
        );
        let mut y = rect.top() + 72.0;
        for needed in &row.breakpoints {
            painter.text(
                Pos2::new(text_x, y),
                Align2::LEFT_TOP,
                format!("{needed}"),
                FontId::proportional(9.5),
                if row.count >= *needed { tier } else { MUTED_2 },
            );
            y += 14.0;
        }
    }

    if response.clicked() {
        app.expanded_trait = if expanded {
            None
        } else {
            Some(row.slug.clone())
        };
    }
    let _ = row.kind;
    let _ = row.active_needed;
}

// ---------------------------------------------------------------- inspector

fn inspector(app: &mut Shared, ui: &mut Ui) {
    let Some(index) = app.selected else {
        ui.label(RichText::new("DETALLE").size(9.5).color(MUTED_2).strong());
        ui.add_space(4.0);
        ui.label(
            RichText::new("Selecciona un campeón del tablero para configurar estrellas, items y notas.")
                .size(10.5)
                .color(MUTED),
        );
        ui.add_space(8.0);

        let mut stage_notes = app.stage_ref().notes.clone();
        ui.label(RichText::new("Notas de la etapa").size(10.0).color(TEXT_SOFT));
        if ui
            .add(
                egui::TextEdit::multiline(&mut stage_notes)
                    .desired_rows(3)
                    .hint_text("Ej. Prioriza subir a nivel 8…")
                    .desired_width(f32::INFINITY),
            )
            .changed()
        {
            app.stage_mut().notes = stage_notes;
            app.mark_dirty();
        }

        ui.add_space(6.0);
        let mut comp_notes = app.comp().notes.clone();
        ui.label(RichText::new("Notas generales").size(10.0).color(TEXT_SOFT));
        if ui
            .add(
                egui::TextEdit::multiline(&mut comp_notes)
                    .desired_rows(3)
                    .hint_text("Plan, augments, posicionamiento…")
                    .desired_width(f32::INFINITY),
            )
            .changed()
        {
            app.comp_mut().notes = comp_notes;
            app.mark_dirty();
        }
        return;
    };

    let Some(unit) = app.stage_ref().board.get(index).and_then(|slot| slot.clone()) else {
        return;
    };
    let Some(champ) = app.data.champion(&unit.champion_slug).cloned() else {
        return;
    };

    ui.horizontal(|ui| {
        let portrait = Rect::from_min_size(ui.cursor().min, Vec2::splat(54.0));
        ui.allocate_space(Vec2::splat(54.0));
        let painter = ui.painter();
        painter.rect_filled(portrait, CornerRadius::same(9), cost_color(champ.cost));
        if let Some(texture) = app.assets.champion(ui.ctx(), &champ.slug) {
            painter.image(
                texture.id(),
                portrait.shrink(2.0),
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
        }
        draw_cost_badge(
            &painter,
            Rect::from_min_size(portrait.left_top() + Vec2::new(3.0, 3.0), Vec2::new(16.0, 15.0)),
            champ.cost,
        );

        ui.add_space(6.0);
        ui.vertical(|ui| {
            ui.label(
                RichText::new(format!("{}g", champ.cost))
                    .size(9.5)
                    .color(MUTED),
            );
            ui.label(
                RichText::new(&champ.name)
                    .size(15.0)
                    .color(TEXT)
                    .strong(),
            );
            ui.horizontal_wrapped(|ui| {
                for trait_slug in &champ.traits {
                    if let Some(tr) = app.data.trait_by_slug(trait_slug) {
                        pill(ui, &tr.name, if tr.kind == "class" { BLUE } else { VIOLET });
                    }
                }
            });
        });
    });

    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new("Estrellas").size(10.0).color(MUTED));
        for star in 1..=3u8 {
            let selected = unit.star == star;
            let label = star.to_string();
            if chip(ui, &label, selected).clicked() {
                app.set_star(star);
            }
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ghost_button(ui, "Quitar").clicked() {
                app.remove_unit(index);
            }
        });
    });

    ui.add_space(8.0);
    ui.label(RichText::new("Items").size(10.0).color(MUTED));
    ui.add_space(2.0);
    for slot in 0..3 {
        let item_slug = unit.items.get(slot).cloned();
        match item_slug {
            Some(slug) => {
                let item_name = app
                    .data
                    .item(&slug)
                    .map(|i| i.name.clone())
                    .unwrap_or_else(|| slug.clone());
                let (rect, response) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 30.0), Sense::click());
                let hovered = response.hovered();
                let painter = ui.painter();
                painter.rect_filled(
                    rect,
                    CornerRadius::same(7),
                    if hovered { alpha(RED, 26) } else { PANEL_2 },
                );
                painter.rect_stroke(
                    rect,
                    CornerRadius::same(7),
                    Stroke::new(1.0, if hovered { alpha(RED, 110) } else { line(18) }),
                    StrokeKind::Inside,
                );
                if let Some(texture) = app.assets.item(ui.ctx(), &slug) {
                    let icon = Rect::from_min_size(
                        rect.left_center() + Vec2::new(4.0, -13.0),
                        Vec2::splat(26.0),
                    );
                    painter.image(
                        texture.id(),
                        icon,
                        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                        Color32::WHITE,
                    );
                }
                painter.text(
                    rect.left_center() + Vec2::new(36.0, 0.0),
                    Align2::LEFT_CENTER,
                    clip_text(&item_name, 30),
                    FontId::proportional(11.0),
                    TEXT_SOFT,
                );
                painter.text(
                    rect.right_center() + Vec2::new(-8.0, 0.0),
                    Align2::RIGHT_CENTER,
                    if hovered { "Quitar" } else { "×" },
                    FontId::proportional(11.0),
                    if hovered { RED } else { MUTED },
                );
                if response.clicked() {
                    app.remove_item(index, slot);
                }
            }
            None => {
                let (rect, response) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 30.0), Sense::click());
                let hovered = response.hovered();
                let painter = ui.painter();
                painter.rect_filled(
                    rect,
                    CornerRadius::same(7),
                    if hovered { PANEL_3 } else { PANEL },
                );
                painter.rect_stroke(
                    rect,
                    CornerRadius::same(7),
                    Stroke::new(1.0, if hovered { alpha(GOLD, 90) } else { line(14) }),
                    StrokeKind::Inside,
                );
                painter.text(
                    rect.left_center() + Vec2::new(10.0, 0.0),
                    Align2::LEFT_CENTER,
                    "+  Añadir objeto",
                    FontId::proportional(11.0),
                    if hovered { GOLD_BRIGHT } else { MUTED },
                );
                if response.clicked() {
                    app.picker_mode = PickerMode::Items;
                }
            }
        }
    }

    ui.add_space(8.0);
    ui.label(RichText::new("Recomendados").size(10.0).color(MUTED));
    ui.add_space(2.0);
    if champ.recommended.is_empty() {
        ui.label(
            RichText::new("Sin recomendaciones para este campeón.")
                .size(10.0)
                .color(MUTED_2),
        );
    } else {
        ui.horizontal_wrapped(|ui| {
            for slug in &champ.recommended {
                let Some(item) = app.data.item(slug).cloned() else {
                    continue;
                };
                let equipped = unit.items.iter().any(|s| s == slug);
                let response = ui.add(
                    egui::Button::new(
                        RichText::new(clip_text(&item.name, 16))
                            .size(10.0)
                            .color(if equipped { GREEN } else { TEXT_SOFT }),
                    )
                    .fill(if equipped { alpha(GREEN, 22) } else { PANEL_2 })
                    .stroke(Stroke::new(
                        1.0,
                        if equipped { alpha(GREEN, 90) } else { line(18) },
                    ))
                    .corner_radius(CornerRadius::same(6)),
                );
                if response.clicked() {
                    app.equip_item(Some(index), slug);
                }
                if !item.description.is_empty() {
                    response.on_hover_text(&item.description);
                }
            }
        });
    }

    ui.add_space(8.0);
    let mut note = unit.note.clone();
    if ui
        .add(
            egui::TextEdit::multiline(&mut note)
                .desired_rows(2)
                .hint_text("Nota del campeón…")
                .desired_width(f32::INFINITY),
        )
        .changed()
    {
        if let Some(slot) = app.stage_mut().board.get_mut(index) {
            if let Some(unit) = slot.as_mut() {
                unit.note = note;
            }
        }
        app.mark_dirty();
    }
}

// ---------------------------------------------------------------- center

fn central_panel(app: &mut Shared, ui: &mut Ui) {
    egui::CentralPanel::default()
        .frame(Frame::new().fill(BG).inner_margin(Margin::symmetric(12, 10)))
        .show(ui, |ui| {
            stage_bar(app, ui);
            ui.add_space(4.0);
            board(app, ui);
            ui.add_space(4.0);
            stage_tools(app, ui);
            ui.add_space(8.0);
            picker(app, ui);
        });
}

fn stage_bar(app: &mut Shared, ui: &mut Ui) {
    ui.horizontal(|ui| {
        for (index, stage) in StageId::all().iter().enumerate() {
            let selected = app.stage == *stage;
            let count = app.comp().stages.get(*stage).filled();
            let label = format!("{} {}  ({count})", roman(index), stage_short(stage.as_str()));
            let response = ui.add(
                egui::Button::new(
                    RichText::new(label)
                        .size(12.0)
                        .color(if selected { Color32::from_rgb(22, 17, 8) } else { TEXT_SOFT }),
                )
                .fill(if selected { GOLD } else { PANEL })
                .stroke(Stroke::new(
                    1.0,
                    if selected { GOLD } else { line(18) },
                ))
                .corner_radius(CornerRadius::same(8))
                .min_size(Vec2::new(0.0, 30.0)),
            );
            if response.clicked() {
                app.set_stage(*stage);
            }
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(format!(
                    "{} · {}",
                    stage_range(app.stage.as_str()),
                    stage_hint(app.stage.as_str())
                ))
                .size(10.0)
                .color(MUTED),
            );
        });
    });
}

fn roman(index: usize) -> &'static str {
    match index {
        0 => "I",
        1 => "II",
        _ => "III",
    }
}

fn board(app: &mut Shared, ui: &mut Ui) {
    let avail = ui.available_width();
    let mut grid = crate::hex::HexGrid::new(avail, 6.0, 0.88, 76.0);
    let area_h = grid.height() + 18.0;
    let (area, _) = ui.allocate_exact_size(Vec2::new(avail, area_h), Sense::hover());
    grid.place(area.center().x, area.top() + 14.0);

    ui.painter().text(
        Pos2::new(grid.x0, area.top()),
        Align2::LEFT_TOP,
        "FRENTE",
        FontId::proportional(8.5),
        MUTED_2,
    );
    ui.painter().text(
        Pos2::new(grid.x0 + grid.width(), area.top()),
        Align2::RIGHT_TOP,
        "7 × 4",
        FontId::proportional(8.5),
        MUTED_2,
    );

    app.hovered_cell = None;

    for index in 0..model::BOARD_SIZE {
        let rect = grid.rect(index);
        let response = ui.interact(
            rect,
            ui.scope_id().with(("cell", index)),
            Sense::click_and_drag(),
        );
        if response.hovered() {
            app.hovered_cell = Some(index);
        }

        let unit = app.stage_ref().board[index].clone();
        let Some(unit) = unit else {
            draw_empty_cell(ui, rect, response.hovered());
            if response.clicked() {
                app.selected = None;
            }
            continue;
        };

        let champ = app.data.champion(&unit.champion_slug).cloned();
        let cost = champ.as_ref().map(|c| c.cost).unwrap_or(0);
        let is_selected = app.selected == Some(index);
        let drop_target = app.drag.is_some() && response.hovered();

        draw_unit_cell(
            app,
            ui,
            rect,
            &unit,
            cost,
            response.hovered(),
            is_selected,
            drop_target,
        );

        let d = 19.0;
        let remove_rect = Rect::from_min_size(
            Pos2::new(rect.right() - d - 1.0, rect.top() + 1.0),
            Vec2::splat(d),
        );
        let remove = ui.interact(
            remove_rect,
            ui.scope_id().with(("remove", index)),
            Sense::click(),
        );
        let painter = ui.painter();
        let hovered = remove.hovered();
        let opacity = if hovered || is_selected { 1.0 } else { 0.34 };
        painter.circle_filled(
            remove_rect.center(),
            d * 0.5,
            if hovered {
                alpha(RED, 240)
            } else {
                Color32::from_rgba_unmultiplied(7, 10, 18, (220.0 * opacity) as u8)
            },
        );
        painter.circle_stroke(
            remove_rect.center(),
            d * 0.5,
            Stroke::new(
                1.0,
                if hovered {
                    RED
                } else {
                    Color32::from_rgba_unmultiplied(255, 255, 255, (90.0 * opacity) as u8)
                },
            ),
        );
        painter.text(
            remove_rect.center(),
            Align2::CENTER_CENTER,
            "×",
            FontId::proportional(12.0),
            if hovered {
                Color32::WHITE
            } else {
                Color32::from_rgba_unmultiplied(255, 255, 255, (230.0 * opacity) as u8)
            },
        );
        if remove.clicked() {
            app.remove_unit(index);
            continue;
        }

        if response.drag_started() {
            app.drag = Some(Drag::Unit(index));
        }
        if response.clicked() {
            app.selected = Some(index);
        }
        if response.secondary_clicked() {
            app.remove_unit(index);
        }
    }
}

fn draw_empty_cell(ui: &Ui, rect: Rect, hovered: bool) {
    let painter = ui.painter();
    let top = if hovered { alpha(GOLD, 90) } else { HEX_EMPTY_FILL_TOP };
    let bottom = if hovered {
        alpha(GOLD, 36)
    } else {
        HEX_EMPTY_FILL_BOTTOM
    };
    crate::hex::gradient(painter, rect, top, bottom);
    crate::hex::stroke(
        painter,
        rect,
        Stroke::new(
            1.0,
            if hovered { alpha(GOLD, 170) } else { HEX_EMPTY_LINE },
        ),
    );
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        "+",
        FontId::proportional(15.0),
        if hovered { GOLD } else { line(70) },
    );
}

fn draw_unit_cell(
    app: &mut Shared,
    ui: &Ui,
    rect: Rect,
    unit: &crate::model::Unit,
    cost: u8,
    hovered: bool,
    selected: bool,
    drop_target: bool,
) {
    let painter = ui.painter();
    let color = cost_color(cost);
    let top = if hovered || selected {
        crate::hex::mix(color, Color32::WHITE, 0.18)
    } else {
        color
    };
    let bottom = crate::hex::mix(color, Color32::BLACK, 0.62);
    crate::hex::gradient(painter, rect, top, bottom);

    // CSS: inset 4% 4% 8%.
    let img = Rect::from_min_max(
        Pos2::new(
            rect.left() + rect.width() * 0.04,
            rect.top() + rect.height() * 0.04,
        ),
        Pos2::new(
            rect.right() - rect.width() * 0.04,
            rect.bottom() - rect.height() * 0.08,
        ),
    );
    if let Some(texture) = app.assets.champion(ui.ctx(), &unit.champion_slug) {
        crate::hex::image(painter, texture.id(), img, 1.07, Color32::WHITE);
    } else {
        crate::hex::fill(painter, img, PANEL_2);
    }

    let stroke_color = if selected || drop_target {
        GOLD
    } else if hovered {
        crate::hex::mix(color, Color32::WHITE, 0.4)
    } else {
        crate::hex::mix(color, Color32::WHITE, 0.18)
    };
    crate::hex::stroke(
        painter,
        rect,
        Stroke::new(if selected { 2.0 } else { 1.0 }, stroke_color),
    );
    if selected {
        crate::hex::stroke(painter, rect.expand(2.0), Stroke::new(3.0, alpha(GOLD, 45)));
    }

    // Cost circle at the top-left (CSS: 3px, round badge).
    let d = (rect.width() * 0.21).clamp(13.0, 18.0);
    let center = Pos2::new(rect.left() + 3.0 + d * 0.5, rect.top() + 3.0 + d * 0.5);
    draw_cost_circle(painter, center, d, cost);

    // Stars at the top, centered.
    draw_stars(
        painter,
        rect.center().x,
        rect.top() + rect.height() * 0.08 + 3.0,
        unit.star,
        Color32::from_rgb(255, 233, 168),
    );

    // Items: centered group at the bottom (CSS .hex-items).
    if !unit.items.is_empty() {
        let icon = (rect.width() * 0.20).clamp(14.0, 19.0);
        let gap = 2.0;
        let pad = Vec2::new(4.0, 2.0);
        let n = unit.items.len().min(3) as f32;
        let w = n * icon + (n - 1.0) * gap + pad.x * 2.0;
        let h = icon + pad.y * 2.0;
        let group = Rect::from_min_size(
            Pos2::new(rect.center().x - w * 0.5, rect.bottom() - 1.0 - h),
            Vec2::new(w, h),
        );
        painter.rect_filled(
            group,
            CornerRadius::same(5),
            Color32::from_rgba_unmultiplied(5, 8, 15, 235),
        );
        painter.rect_stroke(
            group,
            CornerRadius::same(5),
            Stroke::new(1.0, line(30)),
            StrokeKind::Inside,
        );
        let mut x = group.left() + pad.x;
        for slug in unit.items.iter().take(3) {
            let icon_rect =
                Rect::from_min_size(Pos2::new(x, group.top() + pad.y), Vec2::splat(icon));
            if let Some(texture) = app.assets.item(ui.ctx(), slug) {
                painter.image(
                    texture.id(),
                    icon_rect,
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                    Color32::WHITE,
                );
            } else {
                painter.rect_filled(icon_rect, CornerRadius::same(2), PANEL_3);
            }
            x += icon + gap;
        }
    }
}

fn stage_tools(app: &mut Shared, ui: &mut Ui) {
    ui.horizontal(|ui| {
        let count = app.stage_ref().filled();
        ui.label(
            RichText::new(format!("{count} unidades en esta etapa"))
                .size(10.5)
                .color(if count > 10 { RED } else { MUTED }),
        );
        ui.add_space(12.0);

        let others: Vec<StageId> = StageId::all()
            .into_iter()
            .filter(|s| *s != app.stage)
            .collect();
        let mut source = others[0];
        egui::ComboBox::from_id_salt("copy_source")
            .selected_text(stage_short(source.as_str()))
            .width(100.0)
            .show_ui(ui, |ui| {
                for stage in &others {
                    if ui
                        .selectable_label(source == *stage, stage_short(stage.as_str()))
                        .clicked()
                    {
                        source = *stage;
                    }
                }
            });
        if ghost_button(ui, "Copiar tablero").clicked() {
            app.copy_stage(source);
        }
        if ghost_button(ui, "Limpiar").clicked() {
            app.clear_stage();
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new("Arrastra campeones al tablero · clic derecho quita")
                    .size(9.5)
                    .color(MUTED_2),
            );
        });
    });
}

// ---------------------------------------------------------------- picker

fn picker(app: &mut Shared, ui: &mut Ui) {
    let size = ui.available_size();
    if size.y < 60.0 {
        return;
    }
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    ui.painter()
        .rect_filled(rect, CornerRadius::same(13), PANEL);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(13),
        Stroke::new(1.0, line(18)),
        StrokeKind::Inside,
    );
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect.shrink(10.0))
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );

    child.horizontal(|ui| {
        ui.label(
            RichText::new("BANCO")
                .size(9.5)
                .color(MUTED_2)
                .strong(),
        );
        ui.add_space(6.0);
        if chip(ui, "Campeones", app.picker_mode == PickerMode::Champions).clicked() {
            app.picker_mode = PickerMode::Champions;
        }
        if chip(ui, "Objetos", app.picker_mode == PickerMode::Items).clicked() {
            app.picker_mode = PickerMode::Items;
        }
        ui.add_space(10.0);
        ui.add(
            egui::TextEdit::singleline(&mut app.search)
                .hint_text("Buscar…")
                .desired_width(190.0),
        );

        if app.picker_mode == PickerMode::Champions {
            ui.add_space(6.0);
            for cost in [1u8, 2, 3, 4, 5, 7] {
                let selected = app.cost_filter == Some(cost);
                if chip(ui, &format!("{cost}g"), selected).clicked() {
                    app.cost_filter = if selected { None } else { Some(cost) };
                }
            }
            if chip(ui, "Todos", app.cost_filter.is_none()).clicked() {
                app.cost_filter = None;
            }
        } else {
            ui.add_space(6.0);
            for (value, label) in [
                ("", "Todos"),
                ("component", "Componente"),
                ("completed", "Completo"),
                ("emblem", "Emblema"),
                ("artifact", "Artefacto"),
            ] {
                let selected = app.item_category == value;
                if chip(ui, label, selected).clicked() {
                    app.item_category = value.to_string();
                }
            }
        }
    });

    child.add_space(4.0);
    let scroll_height = child.available_height();
    egui::ScrollArea::vertical()
        .id_salt("picker_scroll")
        .max_height(scroll_height)
        .auto_shrink([false, false])
        .show(&mut child, |ui| match app.picker_mode {
            PickerMode::Champions => champion_grid(app, ui),
            PickerMode::Items => item_grid(app, ui),
        });
}

fn champion_grid(app: &mut Shared, ui: &mut Ui) {
    let data: &'static crate::data::Data = app.data;
    let query = app.search.trim().to_lowercase();
    let cost_filter = app.cost_filter;
    let mut champions: Vec<&'static crate::data::Champion> = data
        .champions
        .iter()
        .filter(|champ| !champ.hidden)
        .filter(|champ| cost_filter.map(|c| champ.cost == c).unwrap_or(true))
        .filter(|champ| {
            if query.is_empty() {
                return true;
            }
            if champ.name.to_lowercase().contains(&query) {
                return true;
            }
            champ.traits.iter().any(|slug| {
                data.trait_by_slug(slug)
                    .map(|t| t.name.to_lowercase().contains(&query))
                    .unwrap_or(false)
            })
        })
        .collect();
    champions.sort_by(|a, b| a.cost.cmp(&b.cost).then_with(|| a.name.cmp(&b.name)));

    let width = ui.available_width();
    let gap = 6.0f32;
    let card_w = 82.0f32;
    let columns = (((width + gap) / (card_w + gap)).floor() as usize).max(1);

    egui::Grid::new("champion_grid")
        .num_columns(columns)
        .spacing([gap, gap])
        .show(ui, |ui| {
            for (index, champ) in champions.iter().enumerate() {
                champion_card(app, ui, champ);
                if (index + 1) % columns == 0 {
                    ui.end_row();
                }
            }
        });
}

fn champion_card(app: &mut Shared, ui: &mut Ui, champ: &crate::data::Champion) {
    let size = Vec2::new(82.0, 96.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click_and_drag());
    let color = cost_color(champ.cost);
    let hovered = response.hovered();
    let painter = ui.painter();
    painter.rect_filled(
        rect,
        CornerRadius::same(8),
        if hovered { PANEL_3 } else { PANEL_2 },
    );
    painter.rect_stroke(
        rect,
        CornerRadius::same(8),
        Stroke::new(1.0, if hovered { alpha(color, 200) } else { line(16) }),
        StrokeKind::Inside,
    );

    if let Some(texture) = app.assets.champion(ui.ctx(), &champ.slug) {
        let image_rect = Rect::from_min_size(
            Pos2::new(rect.center().x - 29.0, rect.top() + 5.0),
            Vec2::splat(58.0),
        );
        painter.image(
            texture.id(),
            image_rect,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
    }
    draw_cost_badge(
        &painter,
        Rect::from_min_size(rect.left_top() + Vec2::new(3.0, 3.0), Vec2::new(16.0, 14.0)),
        champ.cost,
    );
    painter.text(
        Pos2::new(rect.center().x, rect.bottom() - 8.0),
        Align2::CENTER_BOTTOM,
        clip_text(&champ.name, 14),
        FontId::proportional(10.0),
        if hovered { TEXT } else { TEXT_SOFT },
    );

    if response.clicked() {
        app.place_champion(&champ.slug, app.selected);
    }
    if response.drag_started() {
        app.drag = Some(Drag::Champion(champ.slug.clone()));
    }
    let unlock = champ.unlock.clone().unwrap_or_default();
    let tooltip = format!(
        "{} · {}g\n{}\n{}",
        champ.name,
        champ.cost,
        champ
            .traits
            .iter()
            .filter_map(|slug| app.data.trait_by_slug(slug).map(|t| t.name.clone()))
            .collect::<Vec<_>>()
            .join(" · "),
        unlock
    );
    response.on_hover_text(tooltip);
}

fn item_grid(app: &mut Shared, ui: &mut Ui) {
    let data: &'static crate::data::Data = app.data;
    let query = app.search.trim().to_lowercase();
    let category = app.item_category.clone();
    let mut items: Vec<&'static crate::data::Item> = data
        .items
        .iter()
        .filter(|item| category.is_empty() || item.category == category)
        .filter(|item| {
            query.is_empty()
                || item.name.to_lowercase().contains(&query)
                || item.description.to_lowercase().contains(&query)
        })
        .collect();
    items.sort_by(|a, b| a.name.cmp(&b.name));

    let width = ui.available_width();
    let gap = 6.0f32;
    let card_w = 78.0f32;
    let columns = (((width + gap) / (card_w + gap)).floor() as usize).max(1);

    egui::Grid::new("item_grid")
        .num_columns(columns)
        .spacing([gap, gap])
        .show(ui, |ui| {
            for (index, item) in items.iter().enumerate() {
                item_card(app, ui, item);
                if (index + 1) % columns == 0 {
                    ui.end_row();
                }
            }
        });
}

fn item_card(app: &mut Shared, ui: &mut Ui, item: &crate::data::Item) {
    let size = Vec2::new(78.0, 78.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click_and_drag());
    let hovered = response.hovered();
    let painter = ui.painter();
    painter.rect_filled(
        rect,
        CornerRadius::same(8),
        if hovered { PANEL_3 } else { PANEL_2 },
    );
    painter.rect_stroke(
        rect,
        CornerRadius::same(8),
        Stroke::new(1.0, if hovered { alpha(GOLD, 160) } else { line(16) }),
        StrokeKind::Inside,
    );
    if let Some(texture) = app.assets.item(ui.ctx(), &item.slug) {
        let image_rect = Rect::from_min_size(
            Pos2::new(rect.center().x - 22.0, rect.top() + 5.0),
            Vec2::splat(44.0),
        );
        painter.image(
            texture.id(),
            image_rect,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
    }
    painter.text(
        Pos2::new(rect.center().x, rect.bottom() - 6.0),
        Align2::CENTER_BOTTOM,
        clip_text(&item.name, 13),
        FontId::proportional(9.5),
        if hovered { TEXT } else { TEXT_SOFT },
    );

    if response.clicked() {
        app.equip_item(app.selected, &item.slug);
    }
    if response.drag_started() {
        app.drag = Some(Drag::Item(item.slug.clone()));
    }
    let builds = item
        .builds_from
        .iter()
        .filter_map(|slug| app.data.item(slug).map(|i| i.name.clone()))
        .collect::<Vec<_>>()
        .join(" + ");
    let mut tooltip = format!("{}", item.name);
    if !builds.is_empty() {
        tooltip.push_str(&format!("\n{builds}"));
    }
    if !item.description.is_empty() {
        tooltip.push_str(&format!("\n\n{}", item.description));
    }
    response.on_hover_text(tooltip);
}

// ---------------------------------------------------------------- overlays

fn drag_ghost(app: &mut Shared, ctx: &egui::Context) {
    let Some(drag) = app.drag.clone() else {
        return;
    };
    let Some(pointer) = ctx.pointer_hover_pos() else {
        return;
    };
    let label = match &drag {
        Drag::Champion(slug) => app
            .data
            .champion(slug)
            .map(|c| c.name.clone())
            .unwrap_or_default(),
        Drag::Item(slug) => app.data.item(slug).map(|i| i.name.clone()).unwrap_or_default(),
        Drag::Unit(_) => "Mover".to_string(),
    };
    egui::Area::new(egui::Id::new("drag_ghost"))
        .fixed_pos(pointer + Vec2::new(16.0, 14.0))
        .interactable(false)
        .order(egui::Order::Tooltip)
        .show(ctx, |ui| {
            Frame::new()
                .fill(Color32::from_rgba_unmultiplied(10, 14, 24, 235))
                .stroke(Stroke::new(1.0, alpha(GOLD, 140)))
                .corner_radius(CornerRadius::same(7))
                .inner_margin(Margin::symmetric(8, 4))
                .show(ui, |ui| {
                    ui.label(RichText::new(label).size(11.0).color(GOLD_BRIGHT));
                });
        });
}

fn toast(app: &mut Shared, ctx: &egui::Context) {
    let Some(toast) = &app.toast else {
        return;
    };
    if toast.at.elapsed() > Duration::from_secs(3) {
        app.toast = None;
        return;
    }
    let message = toast.text.clone();
    let error = toast.error;
    egui::Area::new(egui::Id::new("toast"))
        .anchor(Align2::CENTER_BOTTOM, Vec2::new(0.0, -18.0))
        .interactable(false)
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            Frame::new()
                .fill(Color32::from_rgba_unmultiplied(12, 17, 28, 245))
                .stroke(Stroke::new(1.0, if error { alpha(RED, 160) } else { alpha(GOLD, 120) }))
                .corner_radius(CornerRadius::same(8))
                .inner_margin(Margin::symmetric(12, 7))
                .show(ui, |ui| {
                    ui.label(
                        RichText::new(message)
                            .size(11.5)
                            .color(if error { RED } else { TEXT }),
                    );
                });
        });
}

// ---------------------------------------------------------------- widgets

pub fn gold_button(ui: &mut Ui, text: &str) -> Response {
    ui.add(
        egui::Button::new(
            RichText::new(text)
                .size(12.0)
                .color(Color32::from_rgb(22, 17, 8))
                .strong(),
        )
        .fill(GOLD)
        .corner_radius(CornerRadius::same(8))
        .min_size(Vec2::new(0.0, 28.0)),
    )
}

pub fn ghost_button(ui: &mut Ui, text: &str) -> Response {
    ui.add(
        egui::Button::new(RichText::new(text).size(11.5).color(TEXT_SOFT))
            .fill(PANEL_2)
            .stroke(Stroke::new(1.0, line(20)))
            .corner_radius(CornerRadius::same(8))
            .min_size(Vec2::new(0.0, 28.0)),
    )
}

fn chip(ui: &mut Ui, text: &str, selected: bool) -> Response {
    ui.add(
        egui::Button::new(
            RichText::new(text)
                .size(10.5)
                .color(if selected { GOLD_BRIGHT } else { MUTED }),
        )
        .fill(if selected { alpha(GOLD, 26) } else { PANEL_2 })
        .stroke(Stroke::new(
            1.0,
            if selected { alpha(GOLD, 130) } else { line(16) },
        ))
        .corner_radius(CornerRadius::same(6))
        .min_size(Vec2::new(0.0, 22.0)),
    )
}

fn clip_text(value: &str, max: usize) -> String {
    let mut out: String = value.chars().take(max).collect();
    if value.chars().count() > max {
        out.push('…');
    }
    out
}
