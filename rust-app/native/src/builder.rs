#![allow(deprecated)]
use crate::app::{Drag, PickerMode, Shared};
use crate::model;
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
    background(app, &ctx);
    left_panel(app, ui);
    if app.state.comps.is_empty() {
        empty_state(app, &ctx);
        toast(app, &ctx);
        return;
    }
    top_bar(app, ui);
    if app.state.comps.is_empty() {
        empty_state(app, &ctx);
        toast(app, &ctx);
        return;
    }
    overlay_settings(app, ui);
    if app.right_panel_open {
        right_panel(app, ui);
    }
    central_panel(app, ui);
    if app.sidebar_open {
        app.sidebar_search_open = false;
    }
    if app.sidebar_search_open {
        sidebar_search_modal(app, &ctx);
    }
    if app.code_dialog_open {
        code_dialog(app, &ctx);
    }
    if app.add_level_open {
        add_level_modal(app, &ctx);
    }
    if let Some(index) = app.unit_modal {
        let valid = app.preview_variant.is_none()
            && app
                .level_ref()
                .board
                .get(index)
                .map(|slot| slot.is_some())
                .unwrap_or(false);
        if !valid {
            app.unit_modal = None;
        }
    }
    if app.unit_modal.is_some() {
        unit_modal(app, &ctx);
    }
    if app.op_modal_open {
        op_condition_modal(app, &ctx);
    }
    drag_ghost(app, &ctx);
    if ctx.input(|i| i.pointer.any_released()) {
        app.finish_drag();
    }
    toast(app, &ctx);
    if app.dirty {
        ctx.request_repaint_after(Duration::from_millis(500));
    }
    if app.toast.is_some() {
        ctx.request_repaint_after(Duration::from_millis(600));
    }
}

fn empty_state(app: &Shared, ctx: &egui::Context) {
    let sw = sidebar_width(app);
    let screen = ctx.viewport_rect();
    let body = Rect::from_min_max(Pos2::new(sw, screen.top()), screen.max);
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Middle,
        egui::Id::new("empty_state"),
    ));
    painter.text(
        body.center(),
        Align2::CENTER_CENTER,
        "No hay composiciones",
        bold(18.0),
        TEXT_SOFT,
    );
    painter.text(
        body.center() + Vec2::new(0.0, 26.0),
        Align2::CENTER_CENTER,
        "Crea una nueva desde el sidebar",
        FontId::proportional(11.0),
        MUTED,
    );
}

// ---------------------------------------------------------------- shortcuts

fn shortcuts(app: &mut Shared, ctx: &egui::Context) {
    if ctx.egui_wants_keyboard_input() {
        return;
    }
    let level_keys = [
        egui::Key::Num1,
        egui::Key::Num2,
        egui::Key::Num3,
        egui::Key::Num4,
        egui::Key::Num5,
        egui::Key::Num6,
        egui::Key::Num7,
        egui::Key::Num8,
    ];
    for (index, key) in level_keys.iter().enumerate() {
        if ctx.input(|i| i.key_pressed(*key)) {
            app.set_level_index(index);
        }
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

// ---------------------------------------------------------------- background

fn bold(size: f32) -> FontId {
    FontId::new(size, egui::FontFamily::Name("bold".into()))
}

pub const SIDEBAR_W: f32 = 240.0;
pub const SIDEBAR_COLLAPSED_W: f32 = 72.0;
pub const TOP_BAR_H: f32 = 72.0;

fn sidebar_width(app: &Shared) -> f32 {
    if app.sidebar_open {
        SIDEBAR_W
    } else {
        SIDEBAR_COLLAPSED_W
    }
}

fn background(app: &mut Shared, ctx: &egui::Context) {
    let screen = ctx.viewport_rect();
    let sw = sidebar_width(app);
    let painter = ctx.layer_painter(egui::LayerId::background());
    painter.rect_filled(screen, CornerRadius::ZERO, BG);

    let body = Rect::from_min_max(Pos2::new(sw, screen.top()), screen.max);
    painter.rect_filled(body, CornerRadius::ZERO, BODY);

    // Body artwork on top of the flat body colour. It is never squashed: it
    // keeps its aspect ratio and is anchored top-left. If the body is narrower
    // than the image, the canvas crops it on the right; if it is wider, the
    // image grows to the body width. Only the image has opacity.
    let clipped_body = painter.with_clip_rect(body);
    if let Some(texture) = app.assets.ui_image(ctx, "content_bg") {
        let size = texture.size_vec2();
        let ratio = size.y / size.x;
        // Below 1280 px of body width the artwork keeps a fixed size and the
        // body crops it on the right (like an overflowing background). From
        // 1280 px up it scales with the body, always keeping its ratio.
        let width = body.width().max(1280.0);
        let height = width * ratio;
        clipped_body.image(
            texture.id(),
            Rect::from_min_size(body.min, Vec2::new(width, height)),
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::from_white_alpha(204),
        );
    }

    // Sidebar surface + its artwork, always clipped to the rail width.
    let sidebar = Rect::from_min_max(Pos2::ZERO, Pos2::new(sw, screen.bottom()));
    painter.rect_filled(sidebar, CornerRadius::ZERO, BODY);
    if let Some(texture) = app.assets.ui_image(ctx, "sidebar_clean") {
        let art = Rect::from_min_size(
            Pos2::new(0.0, screen.bottom() - 320.0),
            Vec2::new(240.0, 320.0),
        );
        let clipped = painter.with_clip_rect(sidebar);
        clipped.image(
            texture.id(),
            art,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
    }

    painter.line_segment(
        [Pos2::new(sw, screen.top()), Pos2::new(sw, screen.bottom())],
        Stroke::new(1.0, BORDER),
    );
}

// ---------------------------------------------------------------- top bar

fn top_bar(app: &mut Shared, ui: &mut Ui) {
    egui::Panel::top("top")
        .exact_size(TOP_BAR_H)
        .show_separator_line(false)
        .frame(
            Frame::new()
                // Fully transparent: the body artwork must run underneath.
                .fill(Color32::TRANSPARENT)
                .inner_margin(Margin {
                    left: 24,
                    right: 24,
                    top: 0,
                    bottom: 0,
                }),
        )
        .show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    ui.add_space(10.0);
                    let (status, status_color) = if app.active_dirty() {
                        ("BORRADOR", GOLD)
                    } else {
                        ("GUARDADO", GREEN)
                    };
                    ui.horizontal(|ui| {
                        section_bar_colored(ui, status_color);
                        ui.label(RichText::new(status).font(bold(9.0)).color(status_color));
                    });
                    ui.add_space(-6.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        if app.renaming {
                            let mut name = app.comp().name.clone();
                            let text_w = ui
                                .fonts_mut(|f| f.layout_no_wrap(name.clone(), bold(20.0), TEXT))
                                .size()
                                .x;
                            let width = (text_w + 36.0).clamp(200.0, 520.0);
                            let response = ui.add(
                                egui::TextEdit::singleline(&mut name)
                                    .font(bold(20.0))
                                    .text_color(TEXT)
                                    .frame(egui::Frame::NONE)
                                    .margin(Margin {
                                        left: -8,
                                        right: 0,
                                        top: 1,
                                        bottom: 1,
                                    })
                                    .desired_width(width)
                                    .hint_text("Nombre de la composición"),
                            );
                            if app.rename_focus {
                                response.request_focus();
                                if let Some(mut state) =
                                    egui::TextEdit::load_state(ui.ctx(), response.id)
                                {
                                    state.cursor.set_char_range(Some(
                                        egui::text::CCursorRange::two(
                                            egui::text::CCursor::new(0),
                                            egui::text::CCursor::new(name.chars().count()),
                                        ),
                                    ));
                                    state.store(ui.ctx(), response.id);
                                }
                                app.rename_focus = false;
                            }
                            if response.changed() {
                                app.comp_mut().name = name;
                            }

                            let check = small_icon(ui, "check", "Aceptar (Enter)").clicked();
                            let cross = small_icon(ui, "close", "Descartar (Esc)").clicked();
                            let escape = ui.input(|i| i.key_pressed(egui::Key::Escape));
                            let enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
                            // A click on another widget also ends the rename.
                            let clicked_out = response.lost_focus()
                                && ui.input(|i| i.pointer.any_click());

                            if cross || escape {
                                app.renaming = false;
                                app.comp_mut().name = app.rename_backup.clone();
                            } else if check || enter || clicked_out {
                                let trimmed = app.comp().name.trim().to_owned();
                                app.comp_mut().name = if trimmed.is_empty() {
                                    app.rename_backup.clone()
                                } else {
                                    trimmed
                                };
                                app.renaming = false;
                                app.mark_dirty();
                            }
                        } else {
                            let stored = app.comp().name.clone();
                            let shown = if stored.trim().is_empty() {
                                "Sin título"
                            } else {
                                stored.as_str()
                            };
                            let label = ui
                                .add(
                                    egui::Label::new(
                                        RichText::new(shown).font(bold(20.0)).color(TEXT),
                                    )
                                    .sense(Sense::click()),
                                )
                                .on_hover_cursor(egui::CursorIcon::PointingHand);
                            if label.clicked()
                                || small_icon(ui, "edit", "Renombrar composición").clicked()
                            {
                                app.renaming = true;
                                app.rename_focus = true;
                                app.rename_backup = app.comp().name.clone();
                            }
                        }
                    });
                });

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;
                    if save_button(ui).clicked() {
                        save_now(app);
                    }
                    if overlay_button(ui).clicked() {
                        app.overlay_open = !app.overlay_open;
                    }
                    if icon_button(ui, "delete", "Eliminar composición").clicked() {
                        app.delete_comp();
                    }
                    if icon_button(ui, "export", "Exportar composiciones").clicked() {
                        export(app);
                    }
                    if icon_button(ui, "import", "Importar composiciones").clicked() {
                        import(app);
                    }
                    if icon_button(ui, "code", "Código de equipo (importar / copiar)").clicked() {
                        app.code_dialog_open = true;
                        app.code_focus = true;
                        app.code_input.clear();
                    }
                });
            });
        });
}

fn save_now(app: &mut Shared) {
    app.state.settings.last_comp_id = Some(app.comp().id.clone());
    match model::save(&app.state) {
        Ok(_) => {
            app.dirty = false;
            app.dirty_ids.clear();
            app.saved = app.state.clone();
            app.last_saved = Some(std::time::Instant::now());
            app.toast("Composición guardada", false);
        }
        Err(error) => app.toast(format!("No se pudo guardar: {error}"), true),
    }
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

fn code_dialog(app: &mut Shared, ctx: &egui::Context) {
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        app.code_dialog_open = false;
        return;
    }
    let board_slugs: Vec<String> = app
        .level_ref()
        .board
        .iter()
        .flatten()
        .map(|unit| unit.champion_slug.clone())
        .collect();
    let current_code = if board_slugs.is_empty() {
        String::new()
    } else {
        app.data.encode_team_code(&board_slugs)
    };
    let level_number = app.level_ref().level;

    let frame = Frame::new()
        .fill(PANEL_2)
        .stroke(Stroke::new(1.0, alpha(GOLD, 70)))
        .corner_radius(CornerRadius::same(16))
        .inner_margin(Margin::symmetric(18, 16));

    egui::Modal::new(egui::Id::new("team_code_modal"))
        .backdrop_color(Color32::from_black_alpha(140))
        .frame(frame)
        .show(ctx, |ui| {
            ui.set_width(480.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Código de equipo").font(bold(12.5)).color(TEXT));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let close = ui.add(
                        egui::Button::new(RichText::new("✕").size(13.0).color(MUTED))
                            .fill(Color32::TRANSPARENT)
                            .stroke(Stroke::NONE)
                            .min_size(Vec2::splat(22.0)),
                    );
                    if close.clicked() {
                        app.code_dialog_open = false;
                    }
                });
            });
            ui.add_space(6.0);
            ui.label(
                RichText::new(
                    "Pega un código de equipo de guiadeparche o del Team Planner de TFT \
                     (empieza por 02 y termina en TFTSet19).",
                )
                .size(10.0)
                .color(MUTED),
            );
            ui.add_space(10.0);
            let edit = ui.add(
                egui::TextEdit::singleline(&mut app.code_input)
                    .font(FontId::new(13.0, egui::FontFamily::Monospace))
                    .hint_text("02...TFTSet19")
                    .desired_width(f32::INFINITY),
            );
            if app.code_focus {
                edit.request_focus();
                app.code_focus = false;
            }
            let enter = edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                let import_new = ui
                    .add(
                        egui::Button::new(
                            RichText::new("Importar como composición nueva")
                                .font(bold(10.5))
                                .color(GOLD_DEEP),
                        )
                        .fill(GOLD)
                        .stroke(Stroke::NONE)
                        .corner_radius(CornerRadius::same(9))
                        .min_size(Vec2::new(0.0, 32.0)),
                    )
                    .clicked()
                    || enter;
                let import_add = ui
                    .add(
                        egui::Button::new(
                            RichText::new("Añadir al nivel actual")
                                .font(bold(10.5))
                                .color(TEXT_SOFT),
                        )
                        .fill(PANEL_3)
                        .stroke(Stroke::new(1.0, BORDER))
                        .corner_radius(CornerRadius::same(9))
                        .min_size(Vec2::new(0.0, 32.0)),
                    )
                    .clicked();
                if import_new || import_add {
                    let raw = app.code_input.clone();
                    match app.import_team_code(&raw, import_new) {
                        Ok(message) => {
                            app.code_dialog_open = false;
                            app.code_input.clear();
                            app.toast(message, false);
                        }
                        Err(error) => app.toast(error, true),
                    }
                }
            });
            ui.add_space(14.0);
            ui.separator();
            ui.add_space(8.0);
            ui.label(
                RichText::new(format!("CÓDIGO DEL NIVEL · Nv {level_number}"))
                    .font(bold(9.0))
                    .color(MUTED),
            );
            ui.add_space(5.0);
            if current_code.is_empty() {
                ui.label(
                    RichText::new("Añade campeones al tablero para generar un código.")
                        .size(10.0)
                        .color(MUTED_2),
                );
            } else {
                ui.horizontal(|ui| {
                    Frame::new()
                        .fill(INPUT)
                        .stroke(Stroke::new(1.0, BORDER))
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(Margin::symmetric(10, 7))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(&current_code)
                                    .font(FontId::new(11.0, egui::FontFamily::Monospace))
                                    .color(TEXT),
                            );
                        });
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new("Copiar").font(bold(10.0)).color(GOLD_BRIGHT),
                            )
                            .fill(PANEL_3)
                            .stroke(Stroke::new(1.0, alpha(GOLD, 90)))
                            .corner_radius(CornerRadius::same(8))
                            .min_size(Vec2::new(0.0, 30.0)),
                        )
                        .clicked()
                    {
                        ctx.copy_text(current_code.clone());
                        app.toast("Código copiado", false);
                    }
                });
            }
        });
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
    let open = app.sidebar_open;
    let width = if open { SIDEBAR_W } else { SIDEBAR_COLLAPSED_W };
    egui::Panel::left("library")
        .exact_size(width)
        .resizable(false)
        .frame(
            Frame::new()
                .fill(Color32::TRANSPARENT)
                .inner_margin(Margin {
                    left: 16,
                    right: 16,
                    top: 12,
                    bottom: 12,
                }),
        )
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            brand_row(app, ui, open);
            ui.add_space(14.0);
            let divider = ui.available_rect_before_wrap();
            ui.painter().line_segment(
                [
                    Pos2::new(divider.left(), divider.top()),
                    Pos2::new(divider.right(), divider.top()),
                ],
                Stroke::new(1.0, BORDER),
            );
            ui.add_space(19.0);

            if open {
                let (head, _) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 16.0), Sense::hover());
                if let Some(texture) = app.assets.ui_image(ui.ctx(), "composiciones") {
                    ui.painter().image(
                        texture.id(),
                        Rect::from_min_size(
                            Pos2::new(head.left(), head.top() - 1.0),
                            Vec2::new(150.0, 18.0),
                        ),
                        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                        Color32::WHITE,
                    );
                }
                let pill = Rect::from_min_size(
                    Pos2::new(head.right() - 22.0, head.center().y - 7.0),
                    Vec2::new(22.0, 14.0),
                );
                ui.painter()
                    .rect_filled(pill, CornerRadius::same(7), alpha(GOLD, 22));
                ui.painter().text(
                    pill.center(),
                    Align2::CENTER_CENTER,
                    format!("{}", app.state.comps.len()),
                    bold(8.5),
                    GOLD,
                );
                ui.add_space(10.0);
                library_search(app, ui);
            } else {
                let (rect, _) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 16.0), Sense::hover());
                let pill = Rect::from_center_size(rect.center(), Vec2::new(22.0, 14.0));
                ui.painter()
                    .rect_filled(pill, CornerRadius::same(7), alpha(GOLD, 22));
                ui.painter().text(
                    pill.center(),
                    Align2::CENTER_CENTER,
                    format!("{}", app.state.comps.len()),
                    bold(8.5),
                    GOLD,
                );
                ui.add_space(10.0);
                let (rect, response) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 36.0), Sense::click());
                let hovered = response.hovered();
                ui.painter().rect_filled(
                    rect,
                    CornerRadius::same(10),
                    if hovered { PANEL_3 } else { INPUT },
                );
                ui.painter().rect_stroke(
                    rect,
                    CornerRadius::same(10),
                    Stroke::new(1.0, if hovered { alpha(GOLD, 90) } else { BORDER }),
                    StrokeKind::Inside,
                );
                magnifier(
                    ui.painter(),
                    rect.center(),
                    if hovered { GOLD_BRIGHT } else { MUTED },
                );
                if response.clicked() {
                    app.sidebar_search_open = true;
                }
                response.on_hover_text("Buscar composiciones");
            }

            ui.add_space(12.0);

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

            let reserved = 40.0 + 10.0 + 46.0 + 6.0;
            let list_height = (ui.available_height() - reserved).max(96.0);
            egui::ScrollArea::vertical()
                .id_salt("library_scroll")
                .max_height(list_height)
                .auto_shrink([false, false])
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                .show(ui, |ui| {
                    if indices.is_empty() {
                        ui.label(RichText::new("Sin resultados").size(10.5).color(MUTED));
                    }
                    for index in indices {
                        comp_card(app, ui, index, open);
                        ui.add_space(10.0);
                    }
                });

            ui.add_space(6.0);
            if open {
                // Real controls (no artwork baked in the background).
                let (rect, response) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 40.0), Sense::click());
                let hovered = response.hovered();
                let painter = ui.painter();
                painter.rect_filled(
                    rect,
                    CornerRadius::same(10),
                    if hovered { GOLD_BRIGHT } else { GOLD },
                );
                let galley =
                    painter.layout_no_wrap("Nueva composición".to_owned(), bold(10.5), GOLD_DEEP);
                let total = 11.0 + galley.size().x;
                let start = rect.center().x - total * 0.5;
                let plus = Pos2::new(start + 2.5, rect.center().y);
                painter.line_segment(
                    [plus + Vec2::new(-2.5, 0.0), plus + Vec2::new(2.5, 0.0)],
                    Stroke::new(1.6, GOLD_DEEP),
                );
                painter.line_segment(
                    [plus + Vec2::new(0.0, -3.0), plus + Vec2::new(0.0, 3.0)],
                    Stroke::new(1.6, GOLD_DEEP),
                );
                painter.galley(
                    Pos2::new(start + 11.0, rect.center().y - galley.size().y * 0.5),
                    galley,
                    GOLD_DEEP,
                );
                if response.clicked() {
                    app.new_comp();
                }
                response.on_hover_text("Nueva composición");
                ui.add_space(10.0);
                theme_box(ui, true);
            } else {
                let (rect, response) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 40.0), Sense::click());
                let hovered = response.hovered();
                ui.painter().rect_filled(
                    rect,
                    CornerRadius::same(10),
                    if hovered { GOLD_BRIGHT } else { GOLD },
                );
                // Draw the plus as two bars so it is optically centered, but
                // keep the same footprint as the one baked into the open
                // sidebar button (~5x6 px ink).
                let thickness = 1.5;
                ui.painter().rect_filled(
                    Rect::from_center_size(rect.center(), Vec2::new(5.0, thickness)),
                    CornerRadius::same(1),
                    GOLD_DEEP,
                );
                ui.painter().rect_filled(
                    Rect::from_center_size(rect.center(), Vec2::new(thickness, 6.0)),
                    CornerRadius::same(1),
                    GOLD_DEEP,
                );
                if response.clicked() {
                    app.new_comp();
                }
                response.on_hover_text("Nueva composición");
                ui.add_space(10.0);
                theme_box(ui, false);
            }
        });
}

fn sidebar_search_modal(app: &mut Shared, ctx: &egui::Context) {
    let frame = Frame::new()
        .fill(PANEL_2)
        .stroke(Stroke::new(1.0, alpha(GOLD, 70)))
        .corner_radius(CornerRadius::same(16))
        .inner_margin(Margin::symmetric(18, 16));

    let modal = egui::Modal::new(egui::Id::new("sidebar_search_modal"))
        .backdrop_color(Color32::from_black_alpha(140))
        .frame(frame)
        .show(ctx, |ui| {
            ui.set_width(440.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Buscar composición")
                        .font(bold(12.0))
                        .color(TEXT),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let close = ui.add(
                        egui::Button::new(RichText::new("×").size(13.0).color(MUTED))
                            .fill(Color32::TRANSPARENT)
                            .stroke(Stroke::NONE)
                            .min_size(Vec2::splat(22.0)),
                    );
                    if close.clicked() {
                        ui.close();
                    }
                });
            });
            ui.add_space(10.0);

            let edit = ui.add(
                egui::TextEdit::singleline(&mut app.lib_search)
                    .font(FontId::proportional(11.0))
                    .hint_text("Nombre o nota de la composición…")
                    .desired_width(f32::INFINITY),
            );
            edit.request_focus();
            ui.add_space(10.0);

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

            let mut chosen = None;
            egui::ScrollArea::vertical()
                .id_salt("sidebar_search_results")
                .max_height(300.0)
                .auto_shrink([false, false])
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                .show(ui, |ui| {
                    if indices.is_empty() {
                        ui.add_space(12.0);
                        ui.label(RichText::new("Sin resultados").size(10.5).color(MUTED));
                    }
                    for index in indices {
                        let comp = &app.state.comps[index];
                        let level_index = if index == app.active {
                            app.level_index.min(comp.levels.len().saturating_sub(1))
                        } else {
                            comp.levels.len().saturating_sub(1)
                        };
                        let items = comp.levels[level_index]
                            .board
                            .iter()
                            .flatten()
                            .filter(|unit| !unit.items.is_empty())
                            .count();
                        let active = index == app.active;
                        let (row, response) = ui.allocate_exact_size(
                            Vec2::new(ui.available_width(), 46.0),
                            Sense::click(),
                        );
                        let hovered = response.hovered();
                        let painter = ui.painter();
                        painter.rect_filled(
                            row,
                            CornerRadius::same(10),
                            if active {
                                CARD_ACTIVE
                            } else if hovered {
                                PANEL_3
                            } else {
                                Color32::from_rgb(16, 20, 27)
                            },
                        );
                        painter.rect_stroke(
                            row,
                            CornerRadius::same(10),
                            Stroke::new(
                                1.0,
                                if active {
                                    alpha(GOLD, 90)
                                } else if hovered {
                                    alpha(GOLD, 60)
                                } else {
                                    BORDER_SOFT
                                },
                            ),
                            StrokeKind::Inside,
                        );
                        painter.text(
                            Pos2::new(row.left() + 12.0, row.top() + 8.0),
                            Align2::LEFT_TOP,
                            clip_text(&comp.name, 36),
                            bold(12.0),
                            if active { TEXT } else { TEXT_SOFT },
                        );
                        painter.text(
                            Pos2::new(row.left() + 12.0, row.bottom() - 9.0),
                            Align2::LEFT_BOTTOM,
                            if active { "En uso" } else { "Guardada" },
                            FontId::proportional(9.0),
                            if active { GOLD } else { GREEN },
                        );
                        painter.text(
                            Pos2::new(row.right() - 12.0, row.center().y),
                            Align2::RIGHT_CENTER,
                            format!("{items} con ítems"),
                            FontId::proportional(9.5),
                            MUTED_2,
                        );
                        if response.clicked() {
                            chosen = Some(index);
                        }
                        ui.add_space(6.0);
                    }
                });

            if let Some(index) = chosen {
                app.select_comp(index);
                app.lib_search.clear();
                app.sidebar_search_open = false;
                ui.close();
            }
        });

    if modal.should_close() {
        app.sidebar_search_open = false;
    }
}

fn brand_row(app: &mut Shared, ui: &mut Ui, open: bool) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 48.0), Sense::hover());
    let painter = ui.painter();

    if open {
        // The wordmark is taken pixel-for-pixel from the Penpot board.
        if let Some(texture) = app.assets.ui_image(ui.ctx(), "brand") {
            painter.image(
                texture.id(),
                Rect::from_min_size(
                    Pos2::new(rect.left(), rect.top() + 6.0),
                    Vec2::new(174.0, 44.0),
                ),
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
        }

        // The collapse control is centered with the brand and uses the
        // same 32x32 footprint as the mark.
        let button = Rect::from_min_size(
            Pos2::new(rect.right() - 32.0, rect.top() + 8.0),
            Vec2::splat(32.0),
        );
        let response = ui.interact(button, ui.id().with("sidebar_collapse"), Sense::click());
        let hovered = response.hovered();
        painter.rect_filled(
            button,
            CornerRadius::same(8),
            if hovered { GOLD_BRIGHT } else { GOLD },
        );
        chevron(painter, button.center(), GOLD_DEEP, true);
        if response.clicked() {
            app.set_sidebar_open(false);
        }
        response.on_hover_text("Colapsar sidebar");
    } else {
        // Only the mark remains in the collapsed header; it is also the
        // control that opens the sidebar again. The 32x32 button is centered
        // horizontally in the collapsed sidebar.
        let logo = Rect::from_min_size(
            Pos2::new(rect.left() + 4.0, rect.top() + 8.0),
            Vec2::splat(32.0),
        );
        if let Some(texture) = app.assets.ui_image(ui.ctx(), "logo") {
            painter.image(
                texture.id(),
                logo,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
        }
        let response = ui.interact(logo, ui.id().with("sidebar_expand"), Sense::click());
        if response.hovered() {
            painter.rect_stroke(
                logo.expand(2.0),
                CornerRadius::same(8),
                Stroke::new(1.0, alpha(GOLD, 120)),
                StrokeKind::Inside,
            );
        }
        if response.clicked() {
            app.set_sidebar_open(true);
        }
        response.on_hover_text("Abrir sidebar");
    }
}

fn library_search(app: &mut Shared, ui: &mut Ui) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 36.0), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(10), INPUT);
    painter.rect_stroke(
        rect,
        CornerRadius::same(10),
        Stroke::new(1.0, BORDER),
        StrokeKind::Inside,
    );
    magnifier(
        &painter,
        Pos2::new(rect.left() + 15.0, rect.center().y),
        MUTED,
    );

    let text_rect = Rect::from_min_size(
        Pos2::new(rect.left() + 35.0, rect.top() + 8.0),
        Vec2::new(width - 45.0, 20.0),
    );
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(text_rect)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    child.add(
        egui::TextEdit::singleline(&mut app.lib_search)
            .frame(egui::Frame::NONE)
            .font(FontId::proportional(10.5))
            .hint_text("Buscar composición")
            .margin(Margin::symmetric(0, 0))
            .desired_width(f32::INFINITY),
    );
}

fn comp_card(app: &mut Shared, ui: &mut Ui, index: usize, open: bool) {
    let comp = &app.state.comps[index];
    let name = comp.name.clone();
    let level_index = if index == app.active {
        app.level_index.min(comp.levels.len().saturating_sub(1))
    } else {
        comp.levels.len().saturating_sub(1)
    };
    let with_items = comp.levels[level_index]
        .board
        .iter()
        .flatten()
        .filter(|unit| !unit.items.is_empty())
        .count();
    let is_active = index == app.active;
    let width = ui.available_width();

    if !open {
        let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 40.0), Sense::click());
        let hovered = response.hovered();
        let painter = ui.painter();
        painter.rect_filled(
            rect,
            CornerRadius::same(14),
            if is_active { CARD_ACTIVE } else { PANEL_2 },
        );
        painter.rect_stroke(
            rect,
            CornerRadius::same(14),
            Stroke::new(
                1.0,
                if is_active {
                    alpha(GOLD, 140)
                } else if hovered {
                    alpha(GOLD, 70)
                } else {
                    BORDER
                },
            ),
            StrokeKind::Inside,
        );
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            initials(&name),
            FontId::proportional(12.0),
            if is_active { GOLD_BRIGHT } else { TEXT_SOFT },
        );
        if response.clicked() {
            app.select_comp(index);
        }
        response.on_hover_text(name);
        return;
    }

    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 67.0), Sense::click());
    let hovered = response.hovered();
    let painter = ui.painter();
    if is_active {
        let mut mesh = egui::Mesh::default();
        mesh.colored_vertex(rect.left_top(), Color32::from_rgb(26, 31, 41));
        mesh.colored_vertex(rect.right_top(), Color32::from_rgb(26, 31, 41));
        mesh.colored_vertex(rect.left_bottom(), Color32::from_rgb(16, 20, 27));
        mesh.colored_vertex(rect.right_bottom(), Color32::from_rgb(16, 20, 27));
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(1, 3, 2);
        painter.add(egui::Shape::mesh(mesh));
    } else {
        painter.rect_filled(
            rect,
            CornerRadius::same(14),
            if hovered {
                PANEL_2
            } else {
                Color32::from_rgb(16, 20, 27)
            },
        );
    }
    painter.rect_stroke(
        rect,
        CornerRadius::same(14),
        Stroke::new(
            1.0,
            if is_active {
                alpha(GOLD, 56)
            } else if hovered {
                alpha(GOLD, 60)
            } else {
                BORDER
            },
        ),
        StrokeKind::Inside,
    );

    painter.text(
        Pos2::new(rect.left() + 13.0, rect.top() + 11.0),
        Align2::LEFT_TOP,
        clip_text(&name, 26),
        bold(13.0),
        if is_active { TEXT } else { TEXT_SOFT },
    );
    let is_dirty = app.comp_dirty(index);
    let (pill_label, pill_color, pill_w) = if is_dirty {
        ("Borrador", GOLD, 56.0)
    } else {
        ("Guardado", GREEN, 58.0)
    };
    let pill = Rect::from_min_size(
        Pos2::new(rect.left() + 12.0, rect.top() + 39.0),
        Vec2::new(pill_w, 14.0),
    );
    painter.rect_filled(pill, CornerRadius::same(7), alpha(pill_color, 22));
    painter.text(
        pill.center(),
        Align2::CENTER_CENTER,
        pill_label,
        bold(8.5),
        pill_color,
    );
    painter.text(
        Pos2::new(rect.left() + 75.0, rect.top() + 41.0),
        Align2::LEFT_TOP,
        format!("{with_items} con ítems"),
        FontId::proportional(9.5),
        MUTED_2,
    );
    painter.circle_filled(
        Pos2::new(rect.right() - 10.0, rect.top() + 14.0),
        2.6,
        if is_active { GOLD } else { GREEN },
    );

    if response.clicked() {
        app.select_comp(index);
    }
}

fn initials(name: &str) -> String {
    let mut chars = name
        .split_whitespace()
        .next()
        .unwrap_or("?")
        .chars()
        .filter(|c| c.is_alphanumeric());
    let first = chars.next().unwrap_or('?');
    let second = chars.next().unwrap_or(' ');
    format!("{first}{second}").to_uppercase()
}

fn theme_box(ui: &mut Ui, open: bool) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(
        Vec2::new(width, if open { 46.0 } else { 46.0 }),
        Sense::hover(),
    );
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(12), Color32::from_rgb(17, 20, 27));
    painter.rect_stroke(
        rect,
        CornerRadius::same(12),
        Stroke::new(1.0, BORDER),
        StrokeKind::Inside,
    );
    if open {
        painter.circle_filled(Pos2::new(rect.left() + 12.0, rect.center().y), 6.5, GOLD);
        painter.text(
            Pos2::new(rect.left() + 34.0, rect.top() + 7.0),
            Align2::LEFT_TOP,
            "TEMA VISUAL",
            bold(8.0),
            MUTED_2,
        );
        painter.text(
            Pos2::new(rect.left() + 34.0, rect.bottom() - 8.0),
            Align2::LEFT_BOTTOM,
            "Neutro · Dorado",
            FontId::proportional(11.0),
            Color32::from_rgb(185, 192, 204),
        );
        let c = Pos2::new(rect.right() - 10.0, rect.center().y);
        painter.line_segment(
            [c + Vec2::new(-4.0, -2.0), c + Vec2::new(0.0, 2.0)],
            Stroke::new(1.2, MUTED),
        );
        painter.line_segment(
            [c + Vec2::new(0.0, 2.0), c + Vec2::new(4.0, -2.0)],
            Stroke::new(1.2, MUTED),
        );
    } else {
        painter.circle_filled(rect.center(), 8.0, GOLD);
        painter.circle_filled(
            Pos2::new(rect.center().x + 5.0, rect.center().y + 4.0),
            5.0,
            Color32::from_rgb(154, 166, 188),
        );
    }
}

// ---------------------------------------------------------------- right panel

fn right_panel(app: &mut Shared, ui: &mut Ui) {
    egui::Panel::right("right")
        .exact_size(340.0)
        .resizable(false)
        .show_separator_line(false)
        .frame(
            Frame::new()
                .fill(Color32::TRANSPARENT)
                .inner_margin(Margin {
                    left: 16,
                    right: 24,
                    top: 20,
                    bottom: 20,
                }),
        )
        .show(ui, |ui| {
            let avail = (ui.available_height() - 20.0).max(300.0);
            let syn_h = (avail * 0.46)
                .clamp(268.0, 380.0)
                .min((avail - 196.0).max(220.0));
            synergy_card(app, ui, syn_h);
            ui.add_space(16.0);
            let ins_h = (avail - syn_h - 16.0).max(150.0);
            inspector_card(app, ui, ins_h);
        });
}

fn synergy_card(app: &mut Shared, ui: &mut Ui, height: f32) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(18), CARD);
    painter.rect_stroke(
        rect,
        CornerRadius::same(18),
        Stroke::new(1.0, Color32::from_rgb(37, 43, 54)),
        StrokeKind::Inside,
    );

    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect.shrink(14.0))
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );

    let units = app.level_ref().filled();
    child.horizontal(|ui| {
        section_bar(ui);
        ui.label(RichText::new("SINERGIAS").font(bold(9.0)).color(MUTED));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(format!("{units} unidades"))
                    .size(10.0)
                    .color(if units > 10 { RED } else { MUTED }),
            );
        });
    });
    child.add_space(6.0);

    let rows: Vec<RowView> = {
        let board = &app.level_ref().board;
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

    let scroll_h = child.available_height();
    egui::ScrollArea::vertical()
        .id_salt("synergy_scroll")
        .max_height(scroll_h)
        .auto_shrink([false, false])
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
        .show(&mut child, |ui| {
            if rows.is_empty() {
                ui.add_space(10.0);
                ui.label(
                    RichText::new("Coloca campeones en el tablero para ver las sinergias activas.")
                        .size(10.5)
                        .color(MUTED),
                );
            }
            for row in rows {
                synergy_row(app, ui, row);
                ui.add_space(8.0);
            }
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
    let height = if expanded { 56.0 + 62.0 } else { 56.0 };
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::click());

    let tier = tier_color(&row.tier);
    let painter = ui.painter();
    painter.rect_filled(
        rect,
        CornerRadius::same(10),
        if row.active { CARD_ACTIVE } else { PANEL_2 },
    );
    painter.rect_stroke(
        rect,
        CornerRadius::same(10),
        Stroke::new(
            1.0,
            if row.active {
                alpha(GOLD, 56)
            } else if expanded {
                BORDER
            } else {
                BORDER_SOFT
            },
        ),
        StrokeKind::Inside,
    );

    painter.rect_filled(
        Rect::from_min_size(
            rect.left_top() + Vec2::new(1.0, 8.0),
            Vec2::new(2.5, rect.height() - 16.0),
        ),
        CornerRadius::same(1),
        if row.active { tier } else { MUTED_2 },
    );
    let badge = Rect::from_min_size(rect.left_top() + Vec2::new(8.0, 9.0), Vec2::splat(26.0));
    painter.rect_filled(
        badge,
        CornerRadius::same(7),
        alpha(tier, if row.active { 24 } else { 10 }),
    );
    painter.rect_stroke(
        badge,
        CornerRadius::same(7),
        Stroke::new(1.0, alpha(tier, if row.active { 90 } else { 35 })),
        StrokeKind::Inside,
    );
    if let Some(texture) = app.assets.trait_icon(ui.ctx(), &row.slug) {
        painter.image(
            texture.id(),
            badge.shrink(2.0),
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            if row.active {
                Color32::WHITE
            } else {
                Color32::from_white_alpha(140)
            },
        );
        painter.text(
            Pos2::new(badge.center().x, badge.bottom() + 1.0),
            Align2::CENTER_TOP,
            if row.count > 0 {
                row.count.to_string()
            } else {
                String::new()
            },
            bold(9.0),
            if row.active { tier } else { MUTED_2 },
        );
    } else {
        painter.text(
            badge.center(),
            Align2::CENTER_CENTER,
            initials(&row.name),
            bold(9.0),
            if row.active { tier } else { MUTED_2 },
        );
    }

    let text_x = rect.left() + 42.0;
    painter.text(
        Pos2::new(text_x, rect.top() + 7.0),
        Align2::LEFT_TOP,
        &row.name,
        bold(11.5),
        if row.active { TEXT } else { MUTED },
    );
    painter.text(
        Pos2::new(rect.right() - 10.0, rect.top() + 9.0),
        Align2::RIGHT_TOP,
        tier_label(&row.tier),
        FontId::proportional(9.0),
        tier,
    );

    let mut x = text_x;
    for (index, needed) in row.breakpoints.iter().enumerate() {
        if index > 0 {
            painter.text(
                Pos2::new(x, rect.top() + 25.0),
                Align2::LEFT_TOP,
                "·",
                FontId::proportional(9.0),
                MUTED_2,
            );
            x += 6.0;
        }
        let reached = row.count >= *needed;
        painter.text(
            Pos2::new(x, rect.top() + 25.0),
            Align2::LEFT_TOP,
            needed.to_string(),
            FontId::proportional(9.0),
            if reached { tier } else { MUTED_2 },
        );
        x += if *needed >= 10 { 12.0 } else { 7.0 };
    }

    // Bonus description on its own line, so it never squeezes the row.
    let effect_w = rect.right() - 10.0 - text_x;
    let effect = ellipsize(
        painter,
        &row.effect,
        FontId::proportional(9.0),
        MUTED_2,
        effect_w,
    );
    painter.text(
        Pos2::new(text_x, rect.top() + 40.0),
        Align2::LEFT_TOP,
        effect,
        FontId::proportional(9.0),
        MUTED_2,
    );

    if expanded {
        let text = painter.layout(
            row.description.clone(),
            FontId::proportional(9.5),
            TEXT_SOFT,
            rect.width() - 24.0,
        );
        let clipped = painter.with_clip_rect(Rect::from_min_max(
            Pos2::new(rect.left() + 12.0, rect.top() + 56.0),
            Pos2::new(rect.right() - 10.0, rect.bottom() - 6.0),
        ));
        clipped.galley(
            Pos2::new(rect.left() + 12.0, rect.top() + 57.0),
            text,
            TEXT_SOFT,
        );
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

fn inspector_card(app: &mut Shared, ui: &mut Ui, height: f32) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(18), CARD);
    painter.rect_stroke(
        rect,
        CornerRadius::same(18),
        Stroke::new(1.0, Color32::from_rgb(37, 43, 54)),
        StrokeKind::Inside,
    );
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect.shrink(14.0))
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    let scroll_h = child.available_height();
    egui::ScrollArea::vertical()
        .id_salt("inspector_scroll")
        .max_height(scroll_h)
        .auto_shrink([false, false])
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
        .show(&mut child, |ui| inspector(app, ui));
}

fn inspector(app: &mut Shared, ui: &mut Ui) {
    ui.horizontal(|ui| {
        section_bar(ui);
        ui.label(RichText::new("DETALLE").font(bold(9.5)).color(MUTED));
    });
    ui.add_space(10.0);

    let (empty, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 64.0), Sense::hover());
    {
        let painter = ui.painter();
        painter.rect_filled(empty, CornerRadius::same(12), PANEL_2);
        painter.rect_stroke(
            empty,
            CornerRadius::same(12),
            Stroke::new(1.0, BORDER_SOFT),
            StrokeKind::Inside,
        );
        painter.text(
            Pos2::new(empty.left() + 14.0, empty.top() + 12.0),
            Align2::LEFT_TOP,
            "?",
            FontId::proportional(17.0),
            GOLD,
        );
        painter.text(
            Pos2::new(empty.left() + 42.0, empty.top() + 13.0),
            Align2::LEFT_TOP,
            "Sin selección",
            bold(11.5),
            TEXT_SOFT,
        );
        painter.text(
            Pos2::new(empty.left() + 42.0, empty.top() + 32.0),
            Align2::LEFT_TOP,
            "Haz clic en una unidad para configurarla",
            FontId::proportional(9.0),
            MUTED,
        );
    }
    ui.add_space(14.0);

    // ---- OP condition (champion of the final comp + key item)
    ui.horizontal(|ui| {
        section_bar_colored(ui, VIOLET);
        ui.label(RichText::new("CONDICIÓN OP").font(bold(9.5)).color(MUTED));
    });
    ui.add_space(8.0);
    match app.level_ref().op_condition.clone() {
        Some(cond) => {
            let champ_name = app
                .data
                .champion(&cond.champion)
                .map(|champ| champ.name.clone())
                .unwrap_or_else(|| cond.champion.clone());
            let item_label = app.data.item_label(&cond.item);
            let base = crate::data::item_base(&cond.item).to_string();
            let radiant = crate::data::is_radiant_item(&cond.item);
            let cost = app
                .data
                .champion(&cond.champion)
                .map(|champ| champ.cost)
                .unwrap_or(1);
            let item_desc = app
                .data
                .item(&base)
                .map(|item| item.description.clone())
                .unwrap_or_default();
            Frame::new()
                .fill(PANEL_2)
                .stroke(Stroke::new(1.0, alpha(GOLD, 80)))
                .corner_radius(CornerRadius::same(12))
                .inner_margin(Margin::symmetric(10, 9))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        let (hex_rect, hex_resp) =
                            ui.allocate_exact_size(Vec2::new(34.0, 38.6), Sense::hover());
                        {
                            let painter = ui.painter();
                            let coil = cost_color(cost);
                            crate::hex::fill(painter, hex_rect, alpha(coil, 55));
                            if let Some(texture) = app.assets.champion(ui.ctx(), &cond.champion) {
                                crate::hex::image(painter, texture.id(), hex_rect, 1.07, Color32::WHITE);
                            } else {
                                crate::hex::fill(painter, hex_rect, coil);
                            }
                            crate::hex::stroke(painter, hex_rect, Stroke::new(1.2, alpha(coil, 220)));
                        }
                        hex_resp.on_hover_text(champ_name.clone());
                        ui.add_space(2.0);
                        ui.label(RichText::new("+").size(11.0).color(MUTED));
                        ui.add_space(2.0);
                        let (item_rect, item_resp) =
                            ui.allocate_exact_size(Vec2::splat(36.0), Sense::hover());
                        {
                            let painter = ui.painter();
                            painter.rect_filled(
                                item_rect,
                                CornerRadius::same(8),
                                if radiant {
                                    alpha(GOLD, 22)
                                } else {
                                    Color32::from_rgb(16, 20, 27)
                                },
                            );
                            painter.rect_stroke(
                                item_rect,
                                CornerRadius::same(8),
                                Stroke::new(
                                    if radiant { 1.5 } else { 1.0 },
                                    if radiant {
                                        alpha(GOLD_BRIGHT, 170)
                                    } else {
                                        BORDER_SOFT
                                    },
                                ),
                                StrokeKind::Inside,
                            );
                            if let Some(texture) = app.assets.item(ui.ctx(), &base) {
                                painter.image(
                                    texture.id(),
                                    item_rect.shrink(4.0),
                                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                                    if radiant {
                                        Color32::from_rgb(255, 244, 214)
                                    } else {
                                        Color32::WHITE
                                    },
                                );
                            }
                        }
                        item_resp.on_hover_text(format!("{item_label}\n\n{item_desc}").trim().to_string());
                        ui.add_space(4.0);
                        ui.vertical(|ui| {
                            ui.label(RichText::new(champ_name).font(bold(10.5)).color(TEXT));
                            ui.label(
                                RichText::new(clip_text(&item_label, 22))
                                    .size(9.0)
                                    .color(if radiant { GOLD_BRIGHT } else { TEXT_SOFT }),
                            );
                        });
                    });
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if ghost_button(ui, "Cambiar").clicked() {
                            app.open_op_modal();
                        }
                        if ghost_button(ui, "Quitar").clicked() {
                            app.clear_op_condition();
                        }
                    });
                });
        }
        None => {
            Frame::new()
                .fill(PANEL_2)
                .stroke(Stroke::new(1.0, BORDER_SOFT))
                .corner_radius(CornerRadius::same(12))
                .inner_margin(Margin::symmetric(10, 8))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new("Sin condición OP").font(bold(10.5)).color(TEXT_SOFT));
                    ui.add_space(2.0);
                    ui.label(
                        RichText::new(
                            "Elige un campeón de la compo final y el objeto clave que la hace OP.",
                        )
                        .size(9.0)
                        .color(MUTED),
                    );
                    ui.add_space(6.0);
                    if ghost_button(ui, "Configurar condición OP").clicked() {
                        app.open_op_modal();
                    }
                });
        }
    }
    ui.add_space(12.0);

    // ---- Notes
    let mut level_notes = app.level_ref().notes.clone();
    ui.label(
        RichText::new("Notas del nivel")
            .font(bold(10.0))
            .color(TEXT_SOFT),
    );
    ui.add_space(4.0);
    Frame::new()
        .fill(PANEL_2)
        .stroke(Stroke::new(1.0, BORDER_SOFT))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::symmetric(8, 6))
        .show(ui, |ui| {
            if ui
                .add(
                    egui::TextEdit::multiline(&mut level_notes)
                        .frame(egui::Frame::NONE)
                        .desired_rows(3)
                        .hint_text("Ej. Prioriza subir a nivel 8.")
                        .desired_width(f32::INFINITY),
                )
                .changed()
            {
                app.level_mut().notes = level_notes;
                app.mark_dirty();
            }
        });

    ui.add_space(10.0);
    let mut comp_notes = app.comp().notes.clone();
    ui.label(
        RichText::new("Notas generales")
            .font(bold(10.0))
            .color(TEXT_SOFT),
    );
    ui.add_space(4.0);
    Frame::new()
        .fill(PANEL_2)
        .stroke(Stroke::new(1.0, BORDER_SOFT))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::symmetric(8, 6))
        .show(ui, |ui| {
            if ui
                .add(
                    egui::TextEdit::multiline(&mut comp_notes)
                        .frame(egui::Frame::NONE)
                        .desired_rows(3)
                        .hint_text("Plan, augments, posicionamiento.")
                        .desired_width(f32::INFINITY),
                )
                .changed()
            {
                app.comp_mut().notes = comp_notes;
                app.mark_dirty();
            }
        });
}

// ---------------------------------------------------------------- center

fn central_panel(app: &mut Shared, ui: &mut Ui) {
    egui::CentralPanel::default()
        .frame(
            Frame::new()
                .fill(Color32::TRANSPARENT)
                .inner_margin(Margin {
                    left: 24,
                    right: 0,
                    top: 20,
                    bottom: 20,
                }),
        )
        .show(ui, |ui| {
            let avail_h = (ui.available_height() - 20.0).max(300.0);
            let card_w = ui.available_width();
            let content_w = (card_w - 24.0).max(200.0);
            let board_w = (content_w - RAIL_W - 12.0).max(200.0);
            let by_width = ((board_w - 39.0) / 7.5).clamp(46.0, 72.0);
            let by_height = ((avail_h - 408.0) / 4.545).clamp(46.0, 72.0);
            let cell = by_width.min(by_height).clamp(46.0, 72.0);
            let grid_h = cell / 0.88 * 4.0 + 18.0;
            let board_h = grid_h + 152.0;

            board_card(app, ui, cell, board_h);
            ui.add_space(16.0);
            let picker_h = (avail_h - board_h - 16.0).max(260.0);
            picker_card(app, ui, picker_h);
        });
}

fn section_bar(ui: &mut Ui) {
    section_bar_colored(ui, GOLD);
}

fn section_bar_colored(ui: &mut Ui, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(3.0, 10.0), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(1), color);
    ui.add_space(1.0);
}

fn panel_icon(painter: &egui::Painter, rect: Rect, kind: &str) {
    if kind == "board" {
        let scale = (rect.height() / 28.0).clamp(0.6, 1.6);
        let hex = Rect::from_center_size(rect.center(), Vec2::splat(24.0 * scale));
        crate::hex::stroke(painter, hex, Stroke::new(1.4, GOLD));
        let s = 3.4 * scale;
        let gap = 2.4 * scale;
        for row in 0..2 {
            for col in 0..2 {
                let cell = Rect::from_min_size(
                    Pos2::new(
                        rect.center().x - s - gap * 0.5 + col as f32 * (s + gap),
                        rect.center().y - s - gap * 0.5 + row as f32 * (s + gap),
                    ),
                    Vec2::splat(s),
                );
                painter.rect_filled(cell, CornerRadius::same(1), GOLD);
            }
        }
        return;
    }

    painter.rect_filled(rect, CornerRadius::same(8), Color32::from_rgb(22, 26, 33));
    painter.rect_stroke(
        rect,
        CornerRadius::same(8),
        Stroke::new(1.0, BORDER),
        StrokeKind::Inside,
    );
    let spread = rect.height() * 0.18;
    for offset in [-spread, 0.0, spread] {
        painter.circle_filled(
            Pos2::new(rect.center().x + offset, rect.center().y),
            rect.height() * 0.071,
            GOLD,
        );
    }
}

fn board_card(app: &mut Shared, ui: &mut Ui, cell: f32, height: f32) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(18), CARD);
    painter.rect_stroke(
        rect,
        CornerRadius::same(18),
        Stroke::new(1.0, Color32::from_rgb(37, 43, 54)),
        StrokeKind::Inside,
    );

    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(Rect::from_min_max(
                rect.min + Vec2::new(20.0, 12.0),
                rect.max - Vec2::new(20.0, 12.0),
            ))
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    child.spacing_mut().item_spacing.y = 0.0;
    let content_w = child.available_width();

    // Head ------------------------------------------------------------
    let (head, _) = child.allocate_exact_size(Vec2::new(content_w, 36.0), Sense::hover());
    let units = app.level_ref().filled();
    let title = child
        .painter()
        .layout_no_wrap("TABLERO".to_owned(), bold(10.0), TEXT_SOFT);
    let level_number = app.level_ref().level;
    let desc = child.painter().layout_no_wrap(
        format!("Nivel {level_number} · {units} unidades"),
        bold(8.5),
        alpha(GOLD, 210),
    );
    let title_h = title.size().y;
    let line_gap = 2.0;
    let block_h = title_h + line_gap + desc.size().y;
    let block_top = head.center().y - block_h * 0.5;
    // The icon is as tall as the two text lines together.
    let icon_rect = Rect::from_min_size(
        Pos2::new(head.left(), block_top),
        Vec2::new(block_h, block_h),
    );
    panel_icon(&child.painter(), icon_rect, "board");
    let text_x = head.left() + block_h + 8.0;
    child
        .painter()
        .galley(Pos2::new(text_x, block_top), title, TEXT_SOFT);
    child.painter().galley(
        Pos2::new(text_x, block_top + title_h + line_gap),
        desc,
        alpha(GOLD, 210),
    );

    let level_count = app.comp().levels.len().max(1) as f32;
    let tabs_left = head.left() + RAIL_W + 12.0;
    let available_tabs = (head.right() - 92.0 - 16.0 - tabs_left).max(96.0);
    let tabs_w = (level_count * 56.0 + 34.0).clamp(110.0, available_tabs.min(430.0));
    let tabs_rect = Rect::from_min_size(
        Pos2::new(tabs_left, head.top() + 4.0),
        Vec2::new(tabs_w, 28.0),
    );
    level_tabs(app, &child, tabs_rect);

    let meter_rect = Rect::from_min_size(
        Pos2::new(head.right() - 92.0, head.top() + 4.0),
        Vec2::new(92.0, 28.0),
    );
    unit_meter(&child, meter_rect, units);

    child.add_space(8.0);

    // Level rail + board area ------------------------------------------
    let board_w = (content_w - RAIL_W - 12.0).max(200.0);
    let grid = crate::hex::HexGrid::new(board_w, 6.0, 0.88, cell);
    let pad = 28.0;
    let area_h = grid.height() + pad * 2.0;
    let (row_rect, _) = child.allocate_exact_size(Vec2::new(content_w, area_h), Sense::hover());
    let rail_rect = Rect::from_min_size(row_rect.min, Vec2::new(RAIL_W, area_h));
    level_rail(app, &mut child, rail_rect);
    let area = Rect::from_min_size(
        Pos2::new(row_rect.left() + RAIL_W + 12.0, row_rect.top()),
        Vec2::new(board_w, area_h),
    );
    let painter = child.painter();
    painter.rect_filled(area, CornerRadius::same(14), SUNKEN);
    painter.rect_stroke(
        area,
        CornerRadius::same(14),
        Stroke::new(1.0, BORDER_SOFT),
        StrokeKind::Inside,
    );
    radial_glow(
        &painter.with_clip_rect(area),
        area.center() + Vec2::new(0.0, -10.0),
        (area.width() * 0.34).min(area.height() * 0.55),
        alpha(GOLD, 26),
    );
    let mark_size = (area.height() * 0.92).min(area.width() * 0.42);
    let watermark = Rect::from_center_size(area.center(), Vec2::splat(mark_size));
    crate::hex::stroke(
        &painter.with_clip_rect(area),
        watermark,
        Stroke::new(1.0, alpha(GOLD, 12)),
    );

    let mut grid = grid;
    grid.place(area.center().x, area.top() + pad);

    // Corner marks.
    let corners = [
        (area.left_top() + Vec2::new(12.0, 12.0), 1.0, 1.0),
        (area.right_top() + Vec2::new(-12.0, 12.0), -1.0, 1.0),
        (area.left_bottom() + Vec2::new(12.0, -12.0), 1.0, -1.0),
        (area.right_bottom() + Vec2::new(-12.0, -12.0), -1.0, -1.0),
    ];
    for (anchor, sx, sy) in corners {
        painter.line_segment(
            [anchor, anchor + Vec2::new(14.0 * sx, 0.0)],
            Stroke::new(2.0, alpha(GOLD, 42)),
        );
        painter.line_segment(
            [anchor, anchor + Vec2::new(0.0, 14.0 * sy)],
            Stroke::new(2.0, alpha(GOLD, 42)),
        );
    }

    board_area(app, &child, &grid);

    child.add_space(10.0);
    let items = app
        .level_ref()
        .board
        .iter()
        .flatten()
        .filter(|unit| !unit.items.is_empty())
        .count();
    let (foot, _) = child.allocate_exact_size(Vec2::new(content_w, 18.0), Sense::hover());
    child.painter().text(
        Pos2::new(foot.left(), foot.center().y),
        Align2::LEFT_CENTER,
        format!("{units} unidades · {items} con items"),
        FontId::proportional(9.5),
        MUTED,
    );
    let footer_hint = match app
        .preview_variant
        .and_then(|variant| app.level_ref().variants.get(variant))
    {
        Some(variant) => format!(
            "{} · clic en una unidad y luego en un campeón del banco para reemplazar · clic en el hexágono dorado para quitar",
            variant.name
        ),
        None => "Arrastra para mover · clic derecho quita".to_string(),
    };
    child.painter().text(
        Pos2::new(foot.right(), foot.center().y),
        Align2::RIGHT_CENTER,
        &footer_hint,
        FontId::proportional(9.0),
        MUTED_2,
    );
}

fn ellipsize(
    painter: &egui::Painter,
    text: &str,
    font: FontId,
    color: Color32,
    max_w: f32,
) -> String {
    if painter
        .layout_no_wrap(text.to_owned(), font.clone(), color)
        .size()
        .x
        <= max_w
    {
        return text.to_owned();
    }
    let mut end = text.chars().count();
    while end > 0 {
        let candidate: String = text.chars().take(end).collect();
        let with_ellipsis = format!("{}…", candidate.trim_end());
        if painter
            .layout_no_wrap(with_ellipsis.clone(), font.clone(), color)
            .size()
            .x
            <= max_w
        {
            return with_ellipsis;
        }
        end -= 1;
    }
    "…".to_owned()
}

fn draw_star_badge(painter: &egui::Painter, center: Pos2, d: f32, stars: u8) {
    let color = Color32::from_rgb(255, 233, 168);
    painter.circle_filled(
        center,
        d * 0.5,
        Color32::from_rgba_unmultiplied(6, 10, 18, 230),
    );
    painter.circle_stroke(center, d * 0.5, Stroke::new(1.0, alpha(GOLD, 130)));
    let galley = painter.layout_no_wrap(
        stars.to_string(),
        bold((d * 0.46).clamp(9.0, 12.0)),
        color,
    );
    let text_w = galley.size().x;
    let text_h = galley.size().y;
    let star_r = d * 0.19;
    let gap = 2.0;
    let total = text_w + gap + star_r * 2.0;
    let left = center.x - total * 0.5;
    painter.galley(Pos2::new(left, center.y - text_h * 0.5), galley, color);
    gold_star(
        painter,
        Pos2::new(left + text_w + gap + star_r, center.y),
        star_r,
        color,
    );
}

fn gold_star(painter: &egui::Painter, center: Pos2, radius: f32, color: Color32) {
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(center, color);
    let mut points = Vec::with_capacity(11);
    for i in 0..=10 {
        let angle = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
        let r = if i % 2 == 0 { radius } else { radius * 0.45 };
        points.push(center + Vec2::new(angle.cos() * r, angle.sin() * r));
    }
    for p in &points {
        mesh.colored_vertex(*p, color);
    }
    for i in 1..=10u32 {
        mesh.add_triangle(0, i, i + 1);
    }
    painter.add(egui::Shape::mesh(mesh));
}

fn radial_glow(painter: &egui::Painter, center: Pos2, radius: f32, inner: Color32) {    if radius <= 0.0 {
        return;
    }
    let segments = 64;
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(center, inner);
    for i in 0..=segments {
        let angle = i as f32 / segments as f32 * std::f32::consts::TAU;
        mesh.colored_vertex(
            center + Vec2::angled(angle) * radius,
            Color32::TRANSPARENT.into(),
        );
    }
    for i in 1..=segments {
        mesh.add_triangle(0, i as u32, i as u32 + 1);
    }
    painter.add(egui::Shape::mesh(mesh));
}

const RAIL_W: f32 = 212.0;

fn variant_badge_rect(rect: Rect) -> Rect {
    let size = (rect.width() * 0.40).clamp(26.0, 38.0);
    let center = Pos2::new(
        rect.center().x + rect.width() * 0.30,
        rect.center().y - rect.height() * 0.30,
    );
    Rect::from_center_size(center, Vec2::new(size * 0.88, size))
}

fn level_tabs(app: &mut Shared, ui: &Ui, rect: Rect) {
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(9), INPUT);
    painter.rect_stroke(
        rect,
        CornerRadius::same(9),
        Stroke::new(1.0, BORDER),
        StrokeKind::Inside,
    );
    let levels: Vec<u8> = app.comp().levels.iter().map(|level| level.level).collect();
    let active = app.level_index.min(levels.len().saturating_sub(1));
    let add_w = 26.0;
    let inner_w = (rect.width() - 8.0 - add_w).max(30.0);
    let seg_w = inner_w / levels.len().max(1) as f32;
    let mut picked: Option<usize> = None;
    let mut add_clicked = false;
    for (index, level) in levels.iter().enumerate() {
        let seg = Rect::from_min_size(
            Pos2::new(rect.left() + 2.0 + seg_w * index as f32, rect.top() + 2.0),
            Vec2::new(seg_w, rect.height() - 4.0),
        );
        let response = ui.interact(seg, ui.id().with(("level_tab", index)), Sense::click());
        let selected = index == active;
        if selected {
            painter.rect_filled(seg, CornerRadius::same(7), GOLD);
        }
        painter.text(
            seg.center(),
            Align2::CENTER_CENTER,
            format!("Nv {level}"),
            bold(if seg_w < 36.0 { 8.0 } else { 9.5 }),
            if selected {
                GOLD_DEEP
            } else if response.hovered() {
                TEXT_SOFT
            } else {
                MUTED
            },
        );
        if response.clicked() {
            picked = Some(index);
        }
    }
    let add_rect = Rect::from_min_size(
        Pos2::new(rect.right() - add_w - 2.0, rect.top() + 2.0),
        Vec2::new(add_w, rect.height() - 4.0),
    );
    let add_response = ui.interact(add_rect, ui.id().with("level_add"), Sense::click());
    if add_response.hovered() {
        painter.rect_filled(add_rect, CornerRadius::same(7), PANEL_3);
    }
    painter.text(
        add_rect.center(),
        Align2::CENTER_CENTER,
        "+",
        bold(14.0),
        if add_response.hovered() {
            GOLD_BRIGHT
        } else {
            GOLD
        },
    );
    if add_response.clicked() {
        add_clicked = true;
    }
    if let Some(index) = picked {
        app.set_level_index(index);
    }
    if add_clicked {
        app.add_level_open = true;
    }
}

fn add_level_modal(app: &mut Shared, ctx: &egui::Context) {
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        app.add_level_open = false;
        return;
    }
    let frame = Frame::new()
        .fill(PANEL_2)
        .stroke(Stroke::new(1.0, alpha(GOLD, 70)))
        .corner_radius(CornerRadius::same(16))
        .inner_margin(Margin::symmetric(18, 16));
    let mut chosen: Option<u8> = None;
    let mut close = false;
    egui::Modal::new(egui::Id::new("add_level_modal"))
        .backdrop_color(Color32::from_black_alpha(140))
        .frame(frame)
        .show(ctx, |ui| {
            ui.set_width(380.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Niveles de la composición")
                        .font(bold(12.5))
                        .color(TEXT),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add(
                            egui::Button::new(RichText::new("x").size(12.0).color(MUTED))
                                .fill(Color32::TRANSPARENT)
                                .stroke(Stroke::NONE)
                                .min_size(Vec2::splat(22.0)),
                        )
                        .clicked()
                    {
                        close = true;
                    }
                });
            });
            ui.add_space(6.0);
            ui.label(
                RichText::new(
                    "Elige el nivel que quieres planificar. Si es nuevo, empieza con una copia del nivel anterior (tablero, variantes y notas).",
                )
                .size(10.0)
                .color(MUTED),
            );
            ui.add_space(10.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                for level in model::MIN_LEVEL..=model::MAX_LEVEL {
                    let exists = app.comp().levels.iter().any(|entry| entry.level == level);
                    let label = if exists {
                        format!("Nv {level} ·")
                    } else {
                        format!("Nv {level}")
                    };
                    let button = egui::Button::new(
                        RichText::new(label)
                            .font(bold(10.5))
                            .color(if exists { GOLD_BRIGHT } else { TEXT }),
                    )
                    .fill(if exists { alpha(GOLD, 22) } else { PANEL_3 })
                    .stroke(Stroke::new(
                        1.0,
                        if exists { alpha(GOLD, 130) } else { BORDER },
                    ))
                    .corner_radius(CornerRadius::same(9))
                    .min_size(Vec2::new(72.0, 34.0));
                    if ui.add(button).clicked() {
                        chosen = Some(level);
                    }
                }
            });
            ui.add_space(8.0);
            ui.label(
                RichText::new("Los niveles con · ya existen: al pulsarlos solo se abren.")
                    .size(9.0)
                    .color(MUTED_2),
            );
        });
    if close {
        app.add_level_open = false;
    }
    if let Some(level) = chosen {
        app.add_level(level);
    }
}

fn unit_modal(app: &mut Shared, ctx: &egui::Context) {
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        app.unit_modal = None;
        app.selected = None;
        return;
    }
    let Some(index) = app.unit_modal else {
        return;
    };
    let Some(unit) = app
        .level_ref()
        .board
        .get(index)
        .and_then(|slot| slot.clone())
    else {
        app.unit_modal = None;
        return;
    };
    let Some(champ) = app.data.champion(&unit.champion_slug).cloned() else {
        app.unit_modal = None;
        return;
    };

    let frame = Frame::new()
        .fill(PANEL_2)
        .stroke(Stroke::new(1.0, alpha(GOLD, 70)))
        .corner_radius(CornerRadius::same(16))
        .inner_margin(Margin::symmetric(18, 16));

    let mut close = false;

    egui::Modal::new(egui::Id::new("unit_config_modal"))
        .backdrop_color(Color32::from_black_alpha(150))
        .frame(frame)
        .show(ctx, |ui| {
            ui.set_width(640.0);
            // ---- Header
            ui.horizontal(|ui| {
                let (portrait, _) = ui.allocate_exact_size(Vec2::splat(54.0), Sense::hover());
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
                    painter,
                    Rect::from_min_size(
                        portrait.left_top() + Vec2::new(3.0, 3.0),
                        Vec2::new(16.0, 15.0),
                    ),
                    champ.cost,
                );
                ui.add_space(8.0);
                ui.vertical(|ui| {
                    ui.label(RichText::new(format!("{}g", champ.cost)).size(9.5).color(MUTED));
                    ui.label(RichText::new(&champ.name).font(bold(15.0)).color(TEXT));
                    ui.horizontal_wrapped(|ui| {
                        for trait_slug in &champ.traits {
                            if let Some(tr) = app.data.trait_by_slug(trait_slug) {
                                pill(
                                    ui,
                                    &tr.name,
                                    if tr.kind == "class" { BLUE } else { VIOLET },
                                );
                            }
                        }
                    });
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                    if ui
                        .add(
                            egui::Button::new(RichText::new("x").size(12.0).color(MUTED))
                                .fill(Color32::TRANSPARENT)
                                .stroke(Stroke::NONE)
                                .min_size(Vec2::splat(22.0)),
                        )
                        .clicked()
                    {
                        close = true;
                    }
                });
            });

            if let Some(unlock) = champ.unlock.clone().filter(|text| !text.trim().is_empty()) {
                ui.add_space(8.0);
                Frame::new()
                    .fill(alpha(GOLD, 14))
                    .stroke(Stroke::new(1.0, alpha(GOLD, 70)))
                    .corner_radius(CornerRadius::same(9))
                    .inner_margin(Margin::symmetric(10, 8))
                    .show(ui, |ui| {
                        // Full width of the dialog, text wraps inside it.
                        let full = ui.available_width();
                        ui.set_min_width(full);
                        ui.horizontal(|ui| {
                            let (rect, _) =
                                ui.allocate_exact_size(Vec2::splat(13.0), Sense::hover());
                            draw_lock(ui.painter(), rect.center(), 12.0, GOLD, PANEL);
                            ui.label(RichText::new("DESBLOQUEO").font(bold(9.0)).color(GOLD));
                        });
                        ui.add_space(2.0);
                        ui.add(
                            egui::Label::new(RichText::new(unlock).size(10.0).color(TEXT_SOFT))
                                .wrap_mode(egui::TextWrapMode::Wrap),
                        );
                    });
            }

            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Estrellas").size(10.0).color(MUTED));
                for star in 1..=3u8 {
                    if chip(ui, &star.to_string(), unit.star == star).clicked() {
                        app.set_star(star);
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ghost_button(ui, "Quitar del tablero").clicked() {
                        app.remove_unit(index);
                        close = true;
                    }
                });
            });

            // ---- Items: horizontal slots like on the board.
            ui.add_space(10.0);
            ui.label(RichText::new("OBJETOS").font(bold(9.0)).color(MUTED));
            ui.add_space(6.0);
            let slot_size = 64.0;
            let slot_gap = 14.0;
            let (row_rect, _) = ui.allocate_exact_size(
                Vec2::new(ui.available_width(), slot_size + 20.0),
                Sense::hover(),
            );
            let mut toggle_slot: Option<usize> = None;
            let mut remove_slot: Option<usize> = None;
            for slot in 0..3 {
                let slot_rect = Rect::from_min_size(
                    Pos2::new(
                        row_rect.left() + slot as f32 * (slot_size + slot_gap),
                        row_rect.top() + 4.0,
                    ),
                    Vec2::splat(slot_size),
                );
                match unit.items.get(slot).cloned() {
                    Some(slug) => {
                        let base = crate::data::item_base(&slug).to_string();
                        let radiant = crate::data::is_radiant_item(&slug);
                        let label = app.data.item_label(&slug);
                        let can_radiant = app.data.can_be_radiant(&base);
                        let response = ui.interact(
                            slot_rect,
                            ui.id().with(("unit_item_slot", slot)),
                            Sense::click(),
                        );
                        let hovered = response.hovered();
                        if can_radiant && hovered {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        let painter = ui.painter();
                        painter.rect_filled(
                            slot_rect,
                            CornerRadius::same(10),
                            if radiant {
                                alpha(GOLD, 22)
                            } else if hovered && can_radiant {
                                PANEL_3
                            } else {
                                Color32::from_rgb(16, 20, 27)
                            },
                        );
                        painter.rect_stroke(
                            slot_rect,
                            CornerRadius::same(10),
                            Stroke::new(
                                if radiant { 1.6 } else { 1.0 },
                                if radiant {
                                    alpha(GOLD_BRIGHT, 170)
                                } else if hovered && can_radiant {
                                    alpha(GOLD, 130)
                                } else {
                                    BORDER_SOFT
                                },
                            ),
                            StrokeKind::Inside,
                        );
                        if let Some(texture) = app.assets.item(ui.ctx(), &base) {
                            painter.image(
                                texture.id(),
                                slot_rect.shrink(9.0),
                                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                                if radiant {
                                    Color32::from_rgb(255, 244, 214)
                                } else {
                                    Color32::WHITE
                                },
                            );
                        }
                        painter.text(
                            Pos2::new(slot_rect.center().x, slot_rect.bottom() + 11.0),
                            Align2::CENTER_CENTER,
                            clip_text(&label, 12),
                            bold(8.5),
                            if radiant { GOLD_BRIGHT } else { TEXT_SOFT },
                        );
                        // Small X button floating on top of the slot.
                        let x_rect = Rect::from_center_size(
                            Pos2::new(slot_rect.right() - 3.0, slot_rect.top() + 3.0),
                            Vec2::splat(18.0),
                        );
                        let x_response = ui.interact(
                            x_rect,
                            ui.id().with(("unit_item_remove", slot)),
                            Sense::click(),
                        );
                        let x_hovered = x_response.hovered();
                        if x_hovered {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        let xp = ui.painter();
                        xp.circle_filled(
                            x_rect.center(),
                            9.0,
                            if x_hovered {
                                alpha(RED, 240)
                            } else {
                                Color32::from_rgb(9, 12, 18)
                            },
                        );
                        xp.circle_stroke(
                            x_rect.center(),
                            9.0,
                            Stroke::new(
                                1.0,
                                if x_hovered {
                                    RED
                                } else {
                                    Color32::from_rgb(96, 102, 114)
                                },
                            ),
                        );
                        xp.text(
                            x_rect.center(),
                            Align2::CENTER_CENTER,
                            "x",
                            bold(10.0),
                            if x_hovered { Color32::WHITE } else { TEXT_SOFT },
                        );
                        if x_response.clicked() {
                            remove_slot = Some(slot);
                        } else if response.clicked() && can_radiant {
                            toggle_slot = Some(slot);
                        }
                        let mut tip = format!(
                            "{}\n{}",
                            label,
                            app.data
                                .item(&base)
                                .map(|item| item.description.clone())
                                .unwrap_or_default()
                        );
                        if can_radiant {
                            tip.push_str(if radiant {
                                "\n\nClic para volver a objeto normal."
                            } else {
                                "\n\nClic para hacerlo Radiante."
                            });
                        } else {
                            tip.push_str("\n\nLos artefactos y emblemas no pueden ser radiantos.");
                        }
                        response.on_hover_text(tip.trim().to_string());
                    }
                    None => {
                        let painter = ui.painter();
                        painter.rect_filled(
                            slot_rect,
                            CornerRadius::same(10),
                            Color32::from_rgb(14, 17, 23),
                        );
                        painter.rect_stroke(
                            slot_rect,
                            CornerRadius::same(10),
                            Stroke::new(1.0, BORDER_SOFT),
                            StrokeKind::Inside,
                        );
                        painter.text(
                            slot_rect.center(),
                            Align2::CENTER_CENTER,
                            "+",
                            FontId::proportional(16.0),
                            Color32::from_rgb(68, 76, 90),
                        );
                        painter.text(
                            Pos2::new(slot_rect.center().x, slot_rect.bottom() + 11.0),
                            Align2::CENTER_CENTER,
                            format!("Objeto {}", slot + 1),
                            FontId::proportional(8.5),
                            MUTED_2,
                        );
                    }
                }
            }
            if let Some(slot) = remove_slot {
                app.remove_item(index, slot);
            }
            if let Some(slot) = toggle_slot {
                app.toggle_radiant(index, slot);
            }
            ui.label(
                RichText::new(
                    "Clic en un objeto para hacerlo Radiante y en la x para quitarlo. Los objetos normales se pueden repetir (hasta 3 veces); los artefactos y los radiantos no.",
                )
                .size(9.0)
                .color(MUTED_2),
            );

            // ---- Add item: grid like the bank picker.
            ui.add_space(10.0);
            ui.label(RichText::new("AÑADIR OBJETO").font(bold(9.0)).color(MUTED));
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut app.unit_item_search)
                        .hint_text("Buscar objeto...")
                        .desired_width(210.0),
                );
                ui.add_space(2.0);
                for (value, label) in [
                    ("completed", "Completos"),
                    ("component", "Componentes"),
                    ("artifact", "Artefactos"),
                    ("emblem", "Emblemas"),
                ] {
                    if chip(ui, label, app.unit_item_category == value).clicked() {
                        app.unit_item_category = value.to_string();
                    }
                }
            });
            ui.add_space(8.0);
            let query = app.unit_item_search.trim().to_lowercase();
            let category = app.unit_item_category.clone();
            let mut list: Vec<&'static crate::data::Item> = app
                .data
                .items
                .iter()
                .filter(|item| item.category == category)
                .filter(|item| {
                    query.is_empty()
                        || item.name.to_lowercase().contains(&query)
                        || item.description.to_lowercase().contains(&query)
                })
                .collect();
            list.sort_by(|a, b| a.name.cmp(&b.name));
            let mut pick: Option<String> = None;
            let width = ui.available_width();
            let columns = (((width + 8.0) / 64.0).floor() as usize).max(1);
            egui::ScrollArea::vertical()
                .id_salt("unit_modal_items")
                .max_height(168.0)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    ui.set_width(width);
                    if list.is_empty() {
                        ui.label(
                            RichText::new("Sin objetos con ese filtro.")
                                .size(10.0)
                                .color(MUTED_2),
                        );
                    } else {
                        egui::Grid::new("unit_modal_items_grid")
                            .num_columns(columns)
                            .spacing([8.0, 6.0])
                            .show(ui, |ui| {
                                for (i, item) in list.iter().enumerate() {
                                    if item_tile(app, ui, item, 56.0, false).clicked() {
                                        pick = Some(item.slug.clone());
                                    }
                                    if (i + 1) % columns == 0 {
                                        ui.end_row();
                                    }
                                }
                            });
                    }
                });
            if let Some(slug) = pick {
                app.equip_item(Some(index), &slug);
            }

            // ---- Recommended items: icon tiles.
            if !champ.recommended.is_empty() {
                ui.add_space(10.0);
                ui.label(RichText::new("RECOMENDADOS").font(bold(9.0)).color(MUTED));
                ui.add_space(5.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                    for slug in &champ.recommended {
                        let Some(item) = app.data.item(slug) else {
                            continue;
                        };
                        let equipped = unit
                            .items
                            .iter()
                            .any(|entry| crate::data::item_base(entry) == slug.as_str());
                        let (rect, response) =
                            ui.allocate_exact_size(Vec2::splat(42.0), Sense::click());
                        let hovered = response.hovered();
                        if hovered {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        let painter = ui.painter();
                        painter.rect_filled(
                            rect,
                            CornerRadius::same(9),
                            if equipped {
                                alpha(GREEN, 20)
                            } else if hovered {
                                PANEL_3
                            } else {
                                Color32::from_rgb(16, 20, 27)
                            },
                        );
                        painter.rect_stroke(
                            rect,
                            CornerRadius::same(9),
                            Stroke::new(
                                if equipped { 1.5 } else { 1.0 },
                                if equipped {
                                    alpha(GREEN, 170)
                                } else if hovered {
                                    alpha(GOLD, 130)
                                } else {
                                    BORDER_SOFT
                                },
                            ),
                            StrokeKind::Inside,
                        );
                        if let Some(texture) = app.assets.item(ui.ctx(), slug) {
                            painter.image(
                                texture.id(),
                                rect.shrink(6.0),
                                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                                Color32::WHITE,
                            );
                        }
                        let tip = format!(
                            "{} · {}\n\n{}",
                            item.name,
                            if equipped {
                                "equipado (clic para añadir otra copia)"
                            } else {
                                "recomendado (clic para equipar)"
                            },
                            item.description
                        );
                        if response.clicked() {
                            let slug = slug.clone();
                            app.equip_item(Some(index), &slug);
                        }
                        response.on_hover_text(tip.trim().to_string());
                    }
                });
            }

            ui.add_space(8.0);
            ui.label(RichText::new("Nota del campeón").size(9.5).color(MUTED));
            ui.add_space(4.0);
            let mut note = unit.note.clone();
            if ui
                .add(
                    egui::TextEdit::multiline(&mut note)
                        .desired_rows(2)
                        .hint_text("Nota del campeón...")
                        .desired_width(f32::INFINITY),
                )
                .changed()
            {
                if let Some(slot) = app.level_mut().board.get_mut(index) {
                    if let Some(unit) = slot.as_mut() {
                        unit.note = note;
                    }
                }
                app.mark_dirty();
            }
        });

    if close {
        app.unit_modal = None;
        app.selected = None;
    }
}

/// Compact item tile (icon + clipped name) used by the modal item grids.
fn item_tile(
    app: &mut Shared,
    ui: &mut Ui,
    item: &'static crate::data::Item,
    width: f32,
    selected: bool,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 64.0), Sense::click());
    let hovered = response.hovered();
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let painter = ui.painter();
    painter.rect_filled(
        rect,
        CornerRadius::same(9),
        if selected {
            alpha(GOLD, 22)
        } else if hovered {
            PANEL_3
        } else {
            Color32::from_rgb(16, 20, 27)
        },
    );
    painter.rect_stroke(
        rect,
        CornerRadius::same(9),
        Stroke::new(
            if selected { 1.5 } else { 1.0 },
            if selected {
                alpha(GOLD, 170)
            } else if hovered {
                alpha(GOLD, 140)
            } else {
                BORDER_SOFT
            },
        ),
        StrokeKind::Inside,
    );
    let icon = Rect::from_center_size(
        Pos2::new(rect.center().x, rect.top() + 27.0),
        Vec2::splat(34.0),
    );
    if let Some(texture) = app.assets.item(ui.ctx(), &item.slug) {
        painter.image(
            texture.id(),
            icon,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
    }
    painter.text(
        Pos2::new(rect.center().x, rect.bottom() - 11.0),
        Align2::CENTER_CENTER,
        clip_text(&item.name, 9),
        bold(8.0),
        if selected {
            GOLD_BRIGHT
        } else if hovered {
            TEXT
        } else {
            TEXT_SOFT
        },
    );
    let builds = item
        .builds_from
        .iter()
        .filter_map(|slug| app.data.item(slug).map(|i| i.name.clone()))
        .collect::<Vec<_>>()
        .join(" + ");
    let mut tooltip = item.name.clone();
    if !builds.is_empty() {
        tooltip.push_str(&format!("\n{builds}"));
    }
    if !item.description.is_empty() {
        tooltip.push_str(&format!("\n\n{}", item.description));
    }
    response.on_hover_text(tooltip)
}

/// "Condición OP" dialog: pick a champion of the final comp and the key item.
fn op_condition_modal(app: &mut Shared, ctx: &egui::Context) {
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        app.close_op_modal();
        return;
    }
    let final_level = app
        .comp()
        .levels
        .last()
        .map(|level| level.level)
        .unwrap_or(model::MIN_LEVEL);
    let mut final_champs: Vec<(String, String, u8)> = Vec::new();
    if let Some(level) = app.comp().levels.last() {
        for unit in level.board.iter().flatten() {
            if final_champs
                .iter()
                .any(|(slug, _, _)| slug == &unit.champion_slug)
            {
                continue;
            }
            if let Some(champ) = app.data.champion(&unit.champion_slug) {
                final_champs.push((champ.slug.clone(), champ.name.clone(), champ.cost));
            }
        }
    }

    let frame = Frame::new()
        .fill(PANEL_2)
        .stroke(Stroke::new(1.0, alpha(GOLD, 70)))
        .corner_radius(CornerRadius::same(16))
        .inner_margin(Margin::symmetric(18, 16));

    let mut close = false;
    let mut save = false;
    let mut clear = false;

    egui::Modal::new(egui::Id::new("op_condition_modal"))
        .backdrop_color(Color32::from_black_alpha(150))
        .frame(frame)
        .show(ctx, |ui| {
            ui.set_width(640.0);
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new("CONDICIÓN OP").font(bold(9.0)).color(GOLD));
                    ui.label(
                        RichText::new("¿Qué hace OP a tu composición?")
                            .font(bold(14.0))
                            .color(TEXT),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                    if ui
                        .add(
                            egui::Button::new(RichText::new("x").size(12.0).color(MUTED))
                                .fill(Color32::TRANSPARENT)
                                .stroke(Stroke::NONE)
                                .min_size(Vec2::splat(22.0)),
                        )
                        .clicked()
                    {
                        close = true;
                    }
                });
            });
            ui.add_space(4.0);
            ui.label(
                RichText::new(format!(
                    "Elige un campeón de la compo final (Nv {final_level}) y el objeto (emblema, artefacto o el que sea) que la hace OP."
                ))
                .size(10.0)
                .color(MUTED),
            );
            ui.add_space(10.0);

            // ---- 1) Champion of the final comp
            ui.label(
                RichText::new("1 · CAMPEÓN DE LA COMPO FINAL")
                    .font(bold(9.0))
                    .color(MUTED),
            );
            ui.add_space(5.0);
            if final_champs.is_empty() {
                ui.label(
                    RichText::new("La compo final todavía no tiene campeones.")
                        .size(10.0)
                        .color(MUTED_2),
                );
            } else {
                let current_champ = app.op_modal_champion.clone();
                let mut picked: Option<String> = None;
                let max_h = if final_champs.len() > 9 { 112.0 } else { 76.0 };
                egui::ScrollArea::vertical()
                    .id_salt("op_modal_champs")
                    .max_height(max_h)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                            for (slug, name, cost) in &final_champs {
                                let selected = current_champ.as_deref() == Some(slug.as_str());
                                let (rect, response) =
                                    ui.allocate_exact_size(Vec2::new(66.0, 74.0), Sense::click());
                                let hovered = response.hovered();
                                if hovered {
                                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                }
                                let painter = ui.painter();
                                painter.rect_filled(
                                    rect,
                                    CornerRadius::same(9),
                                    if selected {
                                        alpha(GOLD, 22)
                                    } else if hovered {
                                        PANEL_3
                                    } else {
                                        Color32::from_rgb(16, 20, 27)
                                    },
                                );
                                painter.rect_stroke(
                                    rect,
                                    CornerRadius::same(9),
                                    Stroke::new(
                                        if selected { 1.5 } else { 1.0 },
                                        if selected {
                                            alpha(GOLD, 160)
                                        } else if hovered {
                                            alpha(GOLD, 70)
                                        } else {
                                            BORDER_SOFT
                                        },
                                    ),
                                    StrokeKind::Inside,
                                );
                                let hex_rect = Rect::from_center_size(
                                    Pos2::new(rect.center().x, rect.top() + 29.0),
                                    Vec2::new(32.0, 36.4),
                                );
                                let coil = cost_color(*cost);
                                crate::hex::fill(painter, hex_rect, alpha(coil, 55));
                                if let Some(texture) = app.assets.champion(ui.ctx(), slug) {
                                    crate::hex::image(painter, texture.id(), hex_rect, 1.07, Color32::WHITE);
                                } else {
                                    crate::hex::fill(painter, hex_rect, coil);
                                }
                                crate::hex::stroke(
                                    painter,
                                    hex_rect,
                                    Stroke::new(
                                        if selected { 1.7 } else { 1.0 },
                                        if selected { GOLD_BRIGHT } else { alpha(coil, 210) },
                                    ),
                                );
                                painter.text(
                                    Pos2::new(rect.center().x, rect.bottom() - 10.0),
                                    Align2::CENTER_CENTER,
                                    clip_text(name, 10),
                                    bold(8.5),
                                    if selected { GOLD_BRIGHT } else { TEXT_SOFT },
                                );
                                if response.clicked() {
                                    picked = Some(slug.clone());
                                }
                            }
                        });
                    });
                if let Some(slug) = picked {
                    app.op_modal_champion = Some(slug);
                }
            }
            ui.add_space(10.0);

            // ---- 2) Key item
            ui.label(RichText::new("2 · OBJETO CLAVE").font(bold(9.0)).color(MUTED));
            ui.add_space(5.0);
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut app.op_modal_search)
                        .hint_text("Buscar objeto...")
                        .desired_width(200.0),
                );
                ui.add_space(2.0);
                for (value, label) in [
                    ("", "Todos"),
                    ("artifact", "Artefactos"),
                    ("emblem", "Emblemas"),
                    ("completed", "Completos"),
                    ("component", "Componentes"),
                ] {
                    if chip(ui, label, app.op_modal_category == value).clicked() {
                        app.op_modal_category = value.to_string();
                    }
                }
            });
            ui.add_space(8.0);
            let query = app.op_modal_search.trim().to_lowercase();
            let category = app.op_modal_category.clone();
            let mut list: Vec<&'static crate::data::Item> = app
                .data
                .items
                .iter()
                .filter(|item| category.is_empty() || item.category == category)
                .filter(|item| {
                    query.is_empty()
                        || item.name.to_lowercase().contains(&query)
                        || item.description.to_lowercase().contains(&query)
                })
                .collect();
            list.sort_by(|a, b| a.name.cmp(&b.name));
            let width = ui.available_width();
            let columns = (((width + 8.0) / 64.0).floor() as usize).max(1);
            let current_item = app.op_modal_item.clone();
            let mut picked: Option<String> = None;
            egui::ScrollArea::vertical()
                .id_salt("op_modal_items")
                .max_height(168.0)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    ui.set_width(width);
                    if list.is_empty() {
                        ui.label(
                            RichText::new("Sin objetos con ese filtro.")
                                .size(10.0)
                                .color(MUTED_2),
                        );
                    } else {
                        egui::Grid::new("op_modal_items_grid")
                            .num_columns(columns)
                            .spacing([8.0, 6.0])
                            .show(ui, |ui| {
                                for (i, item) in list.iter().enumerate() {
                                    let selected =
                                        current_item.as_deref() == Some(item.slug.as_str());
                                    if item_tile(app, ui, item, 56.0, selected).clicked() {
                                        picked = Some(item.slug.clone());
                                    }
                                    if (i + 1) % columns == 0 {
                                        ui.end_row();
                                    }
                                }
                            });
                    }
                });
            if let Some(slug) = picked {
                app.op_modal_item = Some(slug);
            }

            // ---- Summary + actions
            ui.add_space(10.0);
            let champ_name = app
                .op_modal_champion
                .as_deref()
                .and_then(|slug| app.data.champion(slug))
                .map(|champ| champ.name.clone());
            let item_name = app
                .op_modal_item
                .as_deref()
                .map(|slug| app.data.item_label(slug));
            let summary = match (champ_name, item_name) {
                (Some(champ), Some(item)) => format!("Condición OP: {champ} + {item}"),
                (Some(champ), None) => format!("{champ} + (elige un objeto)"),
                (None, Some(item)) => format!("(elige un campeón) + {item}"),
                (None, None) => "Elige un campeón y un objeto".to_string(),
            };
            let can_save = app.op_modal_champion.is_some() && app.op_modal_item.is_some();
            ui.label(
                RichText::new(clip_text(&summary, 70))
                    .font(bold(10.5))
                    .color(if can_save { GOLD_BRIGHT } else { MUTED }),
            );
            ui.add_space(8.0);
            let has_existing = app.level_ref().op_condition.is_some();
            ui.horizontal(|ui| {
                if has_existing && ghost_button(ui, "Quitar condición").clicked() {
                    clear = true;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let save_button = egui::Button::new(
                        RichText::new("Guardar condición")
                            .font(bold(10.0))
                            .color(if can_save { GOLD_DEEP } else { MUTED }),
                    )
                    .fill(if can_save { GOLD } else { PANEL_3 })
                    .stroke(Stroke::new(1.0, if can_save { GOLD } else { BORDER }))
                    .corner_radius(CornerRadius::same(8))
                    .min_size(Vec2::new(132.0, 30.0));
                    if ui.add_enabled(can_save, save_button).clicked() {
                        save = true;
                    }
                    if ghost_button(ui, "Cancelar").clicked() {
                        close = true;
                    }
                });
            });
        });

    if clear {
        app.clear_op_condition();
    } else if save {
        app.save_op_condition();
    } else if close {
        app.close_op_modal();
    }
}

fn level_rail(app: &mut Shared, ui: &mut Ui, rect: Rect) {
    let level_count = app.comp().levels.len().max(1);
    let level_index = app.level_index.min(level_count - 1);
    let number = app.comp().levels[level_index].level;
    let level_up = app.comp().levels[level_index].level_up.clone();
    let rerolls = app.comp().levels[level_index].rerolls.clone();
    let units = app.comp().levels[level_index].filled();
    let variants: Vec<(String, usize)> = app.comp().levels[level_index]
        .variants
        .iter()
        .map(|variant| (variant.name.clone(), variant.swaps.len()))
        .collect();
    let preview = app.preview_variant;
    let board_units: Vec<String> = app.comp().levels[level_index]
        .board
        .iter()
        .flatten()
        .map(|unit| unit.champion_slug.clone())
        .collect();
    let main_units: Vec<(String, bool)> =
        board_units.iter().map(|slug| (slug.clone(), false)).collect();
    let variant_units: Vec<Vec<(String, bool)>> = app.comp().levels[level_index]
        .variants
        .iter()
        .map(|variant| {
            board_units
                .iter()
                .map(|slug| match variant.swaps.iter().find(|swap| &swap.from == slug) {
                    Some(swap) => (swap.to.clone(), true),
                    None => (slug.clone(), false),
                })
                .collect()
        })
        .collect();

    let mut choice: Option<Option<usize>> = None;
    let mut remove_variant: Option<usize> = None;
    let mut add_variant = false;
    let mut remove_current_level = false;

    let mut rail_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    rail_ui.set_clip_rect(rect);
    egui::ScrollArea::vertical()
        .id_salt("level_rail")
        .auto_shrink([false, false])
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
        .show(&mut rail_ui, |ui| {
            ui.set_width(rect.width());
            ui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);

            // Mini card: level-up stage and rerolls for the selected level.
            Frame::new()
                .fill(PANEL_2)
                .stroke(Stroke::new(1.0, BORDER))
                .corner_radius(CornerRadius::same(12))
                .inner_margin(Margin::symmetric(10, 9))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!("Subir a Nv {number}"))
                                .font(bold(10.0))
                                .color(TEXT_SOFT),
                        );
                        if level_count > 1 {
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                let button = ui.add(
                                    egui::Button::new(
                                        RichText::new("Quitar nivel").size(9.0).color(MUTED),
                                    )
                                    .fill(Color32::TRANSPARENT)
                                    .stroke(Stroke::NONE),
                                );
                                if button.clicked() {
                                    remove_current_level = true;
                                }
                                if button.hovered() {
                                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                }
                            });
                        }
                    });
                    ui.add_space(6.0);
                    ui.label(RichText::new("FASE").font(bold(7.5)).color(MUTED_2));
                    ui.add_space(3.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
                        let options = ["2-1", "2-5", "3-2", "3-5", "4-2", "5-1", "6-1"];
                        let current = level_up.trim().to_string();
                        let mut chosen_stage: Option<String> = None;
                        if !current.is_empty() && !options.contains(&current.as_str()) {
                            let _ = chip(ui, &current, true);
                        }
                        for option in options {
                            let selected = current == option;
                            if chip(ui, option, selected).clicked() && !selected {
                                chosen_stage = Some(option.to_string());
                            }
                        }
                        if let Some(stage) = chosen_stage {
                            app.level_mut().level_up = stage;
                            app.mark_dirty();
                        }
                    });
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("REROLLS").font(bold(7.5)).color(MUTED_2));
                        ui.add_space(4.0);
                        Frame::new()
                            .fill(INPUT)
                            .stroke(Stroke::new(1.0, BORDER))
                            .corner_radius(CornerRadius::same(7))
                            .inner_margin(Margin::symmetric(6, 3))
                            .show(ui, |ui| {
                                let mut value = rerolls.clone();
                                let edit = ui.add(
                                    egui::TextEdit::singleline(&mut value)
                                        .id_salt("rail_rerolls")
                                        .font(bold(10.0))
                                        .text_color(TEXT)
                                        .frame(egui::Frame::NONE)
                                        .margin(Margin::symmetric(0, 0))
                                        .desired_width(34.0)
                                        .hint_text("0"),
                                );
                                if edit.changed() {
                                    let cleaned: String = value
                                        .trim()
                                        .chars()
                                        .filter(|c| c.is_ascii_digit() || *c == '.')
                                        .take(4)
                                        .collect();
                                    app.level_mut().rerolls = cleaned;
                                    app.mark_dirty();
                                }
                            });
                    });
                });

            ui.add_space(12.0);
            ui.horizontal(|ui| {
                section_bar_colored(ui, GOLD);
                ui.label(RichText::new("COMPO").font(bold(9.0)).color(MUTED));
            });
            ui.add_space(6.0);

            if rail_comp_card(
                ui,
                &mut app.assets,
                &app.data,
                "Compo main",
                &format!("{} / 10", main_units.len()),
                &main_units,
                preview.is_none(),
            )
            .clicked()
            {
                choice = Some(None);
            }
            ui.add_space(5.0);
            for (variant_index, (name, swaps)) in variants.iter().enumerate() {
                let detail = if *swaps == 1 {
                    "1 cambio".to_string()
                } else {
                    format!("{swaps} cambios")
                };
                let response = rail_comp_card(
                    ui,
                    &mut app.assets,
                    &app.data,
                    name,
                    &detail,
                    &variant_units[variant_index],
                    preview == Some(variant_index),
                );
                if response.clicked() {
                    choice = Some(Some(variant_index));
                } else if response.secondary_clicked() {
                    remove_variant = Some(variant_index);
                }
                response.on_hover_text("Clic para ver esta variante · clic derecho para eliminarla");
                ui.add_space(5.0);
            }

            if units == 0 {
                ui.add_space(2.0);
                ui.label(
                    RichText::new("Añade campeones a la compo main para crear variantes.")
                        .size(9.0)
                        .color(MUTED_2),
                );
            } else if variants.len() < 3 {
                let (row_rect, response) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width(), 30.0),
                    Sense::click(),
                );
                let hovered = response.hovered();
                let painter = ui.painter();
                painter.rect_filled(
                    row_rect,
                    CornerRadius::same(9),
                    if hovered { PANEL_3 } else { Color32::TRANSPARENT },
                );
                painter.rect_stroke(
                    row_rect,
                    CornerRadius::same(9),
                    Stroke::new(1.0, if hovered { alpha(GOLD, 90) } else { BORDER }),
                    StrokeKind::Inside,
                );
                painter.text(
                    row_rect.center(),
                    Align2::CENTER_CENTER,
                    "+ Variante",
                    bold(9.5),
                    if hovered { GOLD_BRIGHT } else { GOLD },
                );
                if response.clicked() {
                    add_variant = true;
                }
            }
            if !variants.is_empty() {
                ui.add_space(6.0);
                ui.label(
                    RichText::new("Clic derecho en una variante para eliminarla.")
                        .size(8.5)
                        .color(MUTED_2),
                );
            }
        });

    if remove_current_level {
        app.remove_level(level_index);
        return;
    }
    if let Some(index) = remove_variant {
        app.remove_variant(index);
    }
    if add_variant {
        app.add_variant();
    }
    if let Some(next) = choice {
        app.preview_variant = if next.is_some() && app.preview_variant == next {
            None
        } else {
            next
        };
        app.selected = None;
    }
}

fn rail_comp_card(
    ui: &mut Ui,
    assets: &mut crate::assets::Assets,
    data: &crate::data::Data,
    label: &str,
    detail: &str,
    units: &[(String, bool)],
    selected: bool,
) -> Response {
    let width = ui.available_width();
    let height = 58.0;
    let (card_rect, response) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    let hovered = response.hovered();
    let painter = ui.painter();
    painter.rect_filled(
        card_rect,
        CornerRadius::same(10),
        if selected {
            alpha(GOLD, 20)
        } else if hovered {
            PANEL_3
        } else {
            Color32::from_rgb(16, 20, 27)
        },
    );
    painter.rect_stroke(
        card_rect,
        CornerRadius::same(10),
        Stroke::new(
            1.0,
            if selected {
                alpha(GOLD, 130)
            } else if hovered {
                alpha(GOLD, 70)
            } else {
                BORDER_SOFT
            },
        ),
        StrokeKind::Inside,
    );
    let dot = Pos2::new(card_rect.left() + 14.0, card_rect.top() + 16.0);
    if selected {
        painter.circle_filled(dot, 4.0, GOLD);
        painter.circle_filled(dot, 1.6, GOLD_DEEP);
    } else {
        painter.circle_stroke(
            dot,
            3.6,
            Stroke::new(1.3, if hovered { TEXT_SOFT } else { MUTED }),
        );
    }
    painter.text(
        Pos2::new(card_rect.left() + 25.0, card_rect.top() + 16.0),
        Align2::LEFT_CENTER,
        label,
        bold(10.0),
        if selected {
            GOLD_BRIGHT
        } else if hovered {
            TEXT
        } else {
            TEXT_SOFT
        },
    );
    if !detail.is_empty() {
        painter.text(
            Pos2::new(card_rect.right() - 10.0, card_rect.top() + 16.0),
            Align2::RIGHT_CENTER,
            detail,
            FontId::proportional(8.5),
            MUTED_2,
        );
    }
    if units.is_empty() {
        painter.text(
            Pos2::new(card_rect.left() + 12.0, card_rect.top() + 40.0),
            Align2::LEFT_CENTER,
            "Sin campeones",
            FontId::proportional(8.5),
            MUTED_2,
        );
    } else {
        let mut x = card_rect.left() + 9.0;
        let top = card_rect.top() + 27.0;
        // Same 0.88 width/height ratio as the board hexes so portraits never squash.
        for (slug, swapped) in units.iter().take(9) {
            let icon = Rect::from_min_size(Pos2::new(x, top), Vec2::new(20.0, 22.7));
            let cost = data.champion(slug).map(|champion| champion.cost).unwrap_or(1);
            let coil = cost_color(cost);
            crate::hex::fill(painter, icon, alpha(coil, 55));
            if let Some(texture) = assets.champion(ui.ctx(), slug) {
                crate::hex::image(painter, texture.id(), icon, 1.07, Color32::WHITE);
            } else {
                crate::hex::fill(painter, icon, coil);
            }
            crate::hex::stroke(
                painter,
                icon,
                Stroke::new(
                    if *swapped { 1.7 } else { 1.0 },
                    if *swapped {
                        GOLD_BRIGHT
                    } else {
                        alpha(coil, 210)
                    },
                ),
            );
            x += 19.0;
        }
    }
    response
}

fn unit_meter(ui: &Ui, rect: Rect, units: usize) {
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(8), Color32::from_rgb(22, 26, 33));
    painter.rect_stroke(
        rect,
        CornerRadius::same(8),
        Stroke::new(1.0, BORDER),
        StrokeKind::Inside,
    );
    for i in 0..10 {
        let center = Pos2::new(rect.left() + 9.0 + i as f32 * 4.6, rect.center().y);
        painter.circle_filled(
            center,
            1.9,
            if i < units.min(10) {
                GOLD
            } else {
                Color32::from_rgba_unmultiplied(138, 144, 153, 70)
            },
        );
    }
    painter.text(
        Pos2::new(rect.right() - 8.0, rect.center().y),
        Align2::RIGHT_CENTER,
        format!("{units}/10"),
        bold(9.5),
        if units > 10 { RED } else { TEXT_SOFT },
    );
}

fn board_area(app: &mut Shared, ui: &Ui, grid: &crate::hex::HexGrid) {
    app.hovered_cell = None;
    for index in 0..model::BOARD_SIZE {
        let rect = grid.rect(index);
        let response = ui.interact(rect, ui.id().with(("cell", index)), Sense::click_and_drag());
        if response.hovered() {
            app.hovered_cell = Some(index);
        }

        let unit = app.level_ref().board[index].clone();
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
        let replacement = app.variant_swap_for(&unit.champion_slug);

        draw_unit_cell(
            app,
            ui,
            rect,
            &unit,
            cost,
            response.hovered(),
            is_selected,
            drop_target,
            replacement.as_deref(),
        );

        if replacement.is_some() {
            let badge_rect = variant_badge_rect(rect);
            let badge = ui.interact(
                badge_rect,
                ui.id().with(("variant_badge", index)),
                Sense::click(),
            );
            if badge.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if badge.clicked() {
                app.remove_variant_swap(&unit.champion_slug);
                continue;
            }
        }

        if app.preview_variant.is_none() {
            let d = (rect.width() * 0.25).clamp(15.0, 19.0);
            let remove_rect = Rect::from_min_size(
                Pos2::new(rect.right() - d - 1.0, rect.top() + 1.0),
                Vec2::splat(d),
            );
            let remove = ui.interact(remove_rect, ui.id().with(("remove", index)), Sense::click());
            let painter = ui.painter();
            let hovered = remove.hovered();
            let opacity = if hovered || is_selected { 1.0 } else { 0.28 };
            if opacity > 0.3 {
                painter.circle_filled(
                    remove_rect.center(),
                    d * 0.5,
                    if hovered {
                        alpha(RED, 240)
                    } else {
                        Color32::from_rgba_unmultiplied(5, 8, 15, (215.0 * opacity) as u8)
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
                    "x",
                    FontId::proportional(12.0),
                    if hovered {
                        Color32::WHITE
                    } else {
                        Color32::from_rgba_unmultiplied(255, 255, 255, 220)
                    },
                );
            }
            if remove.clicked() {
                app.remove_unit(index);
                continue;
            }
        }

        if response.drag_started() && app.preview_variant.is_none() {
            app.drag = Some(Drag::Unit(index));
        }
        if response.clicked() {
            app.selected = Some(index);
            if app.preview_variant.is_none() {
                app.open_unit_modal(index);
            }
        }
        if response.secondary_clicked() {
            if app.preview_variant.is_some() {
                if replacement.is_some() {
                    app.remove_variant_swap(&unit.champion_slug);
                }
            } else {
                app.remove_unit(index);
            }
        }
    }
}

fn draw_empty_cell(ui: &Ui, rect: Rect, hovered: bool) {
    let painter = ui.painter();
    let top = if hovered {
        alpha(GOLD, 90)
    } else {
        HEX_EMPTY_FILL_TOP
    };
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
            if hovered {
                alpha(GOLD, 170)
            } else {
                HEX_EMPTY_LINE
            },
        ),
    );
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        "+",
        FontId::proportional(15.0),
        if hovered {
            GOLD_BRIGHT
        } else {
            HEX_EMPTY_GLYPH
        },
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
    replacement: Option<&str>,
) {
    let painter = ui.painter();
    let color = cost_color(cost);
    let top = if hovered || selected {
        crate::hex::mix(color, Color32::WHITE, 0.18)
    } else {
        color
    };
    let bottom = crate::hex::mix(color, Color32::from_rgb(15, 18, 24), 0.72);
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
        crate::hex::fill(painter, img, cost_color(cost));
        let mark = app
            .data
            .champion(&unit.champion_slug)
            .map(|champ| initials(&champ.name))
            .unwrap_or_else(|| "?".to_string());
        painter.text(
            img.center(),
            Align2::CENTER_CENTER,
            &mark,
            bold(18.0),
            Color32::WHITE,
        );
    }

    if replacement.is_some() {
        crate::hex::fill(painter, img, Color32::from_rgba_unmultiplied(9, 12, 19, 155));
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

    // Star badge at the top-left: number of stars + star icon.
    let d = (rect.width() * 0.32).clamp(24.0, 30.0);
    let center = Pos2::new(rect.left() + 2.0 + d * 0.5, rect.top() + 2.0 + d * 0.5);
    draw_star_badge(painter, center, d, unit.star);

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
            let base = crate::data::item_base(slug);
            let radiant = crate::data::is_radiant_item(slug);
            if let Some(texture) = app.assets.item(ui.ctx(), base) {
                painter.image(
                    texture.id(),
                    icon_rect,
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                    if radiant {
                        Color32::from_rgb(255, 244, 214)
                    } else {
                        Color32::WHITE
                    },
                );
            } else {
                painter.rect_filled(icon_rect, CornerRadius::same(2), PANEL_3);
            }
            if radiant {
                painter.rect_stroke(
                    icon_rect,
                    CornerRadius::same(2),
                    Stroke::new(1.4, GOLD_BRIGHT),
                    StrokeKind::Inside,
                );
            }
            x += icon + gap;
        }
    }

    // Variant preview: replacement champion in a small hex at the top-right.
    if let Some(replacement_slug) = replacement {
        let badge_rect = variant_badge_rect(rect);
        let to_cost = app
            .data
            .champion(replacement_slug)
            .map(|champ| champ.cost)
            .unwrap_or(1);
        crate::hex::fill(painter, badge_rect, cost_color(to_cost));
        if let Some(texture) = app.assets.champion(ui.ctx(), replacement_slug) {
            crate::hex::image(painter, texture.id(), badge_rect, 1.07, Color32::WHITE);
        } else if let Some(champ) = app.data.champion(replacement_slug) {
            painter.text(
                badge_rect.center(),
                Align2::CENTER_CENTER,
                initials(&champ.name),
                bold(9.0),
                Color32::WHITE,
            );
        }
        crate::hex::stroke(painter, badge_rect, Stroke::new(1.6, GOLD_BRIGHT));
    }
}

// ---------------------------------------------------------------- picker

fn picker_card(app: &mut Shared, ui: &mut Ui, height: f32) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(18), CARD);
    painter.rect_stroke(
        rect,
        CornerRadius::same(18),
        Stroke::new(1.0, Color32::from_rgb(37, 43, 54)),
        StrokeKind::Inside,
    );

    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(Rect::from_min_max(
                rect.min + Vec2::new(20.0, 12.0),
                rect.max - Vec2::new(20.0, 12.0),
            ))
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    child.set_clip_rect(Rect::from_min_max(
        rect.min + Vec2::new(20.0, 12.0),
        rect.max - Vec2::new(20.0, 12.0),
    ));
    child.spacing_mut().item_spacing.y = 0.0;
    let content_w = child.available_width();

    let visible_champions = app.data.champions.iter().filter(|c| !c.hidden).count();
    let types = app.data.traits.len();
    let items_count = app.data.items.len();

    let (head, _) = child.allocate_exact_size(Vec2::new(content_w, 36.0), Sense::hover());
    let title = child
        .painter()
        .layout_no_wrap("BANCO".to_owned(), bold(10.0), TEXT_SOFT);
    let subtitle = if app.picker_mode == PickerMode::Champions {
        format!("{visible_champions} campeones · {types} tipos")
    } else {
        format!("{items_count} objetos · por categoría")
    };
    let sub = child
        .painter()
        .layout_no_wrap(subtitle, FontId::proportional(8.5), MUTED_2);
    let title_h = title.size().y;
    let line_gap = 2.0;
    let block_h = title_h + line_gap + sub.size().y;
    let block_top = head.center().y - block_h * 0.5;
    let icon_rect = Rect::from_min_size(
        Pos2::new(head.left(), block_top),
        Vec2::new(block_h, block_h),
    );
    panel_icon(&child.painter(), icon_rect, "picker");
    let text_x = head.left() + block_h + 8.0;
    child
        .painter()
        .galley(Pos2::new(text_x, block_top), title, TEXT_SOFT);
    child.painter().galley(
        Pos2::new(text_x, block_top + title_h + line_gap),
        sub,
        MUTED_2,
    );

    let compact = content_w < 640.0;
    let tabs_x = if compact { 160.0 } else { 194.0 };
    let tabs_w = if compact { 150.0 } else { 168.0 };
    let filter_w = if compact { 112.0 } else { 176.0 };
    let tabs_rect = Rect::from_min_size(
        Pos2::new(head.left() + tabs_x, head.top() + 4.0),
        Vec2::new(tabs_w, 28.0),
    );
    picker_tabs(app, &mut child, tabs_rect);

    let search_x = tabs_rect.right() + 8.0;
    let fixed = tabs_x + tabs_w + 8.0 + filter_w + 38.0;
    let search_w = (content_w - fixed).clamp(70.0, 220.0);
    let search_rect = Rect::from_min_size(
        Pos2::new(search_x, head.top() + 4.0),
        Vec2::new(search_w, 28.0),
    );
    picker_search(app, &mut child, search_rect);

    let filter_rect = Rect::from_min_size(
        Pos2::new(head.right() - filter_w, head.top() + 4.0),
        Vec2::new(filter_w, 28.0),
    );
    child.painter().text(
        Pos2::new(filter_rect.left() - 34.0, head.center().y),
        Align2::LEFT_CENTER,
        "TIPO",
        bold(8.5),
        MUTED_2,
    );
    picker_filter(app, &mut child, filter_rect);

    child.add_space(8.0);
    let body_h = (height - 94.0).max(56.0);
    let (body_rect, _) = child.allocate_exact_size(Vec2::new(content_w, body_h), Sense::hover());
    let body_bottom = body_rect.bottom();
    {
        let mut body = child.new_child(
            egui::UiBuilder::new()
                .max_rect(body_rect)
                .layout(egui::Layout::top_down(egui::Align::Min)),
        );
        body.set_clip_rect(body_rect);
        let clip_bottom = body_rect.bottom();
        egui::ScrollArea::vertical()
            .id_salt("picker_scroll")
            .max_height(body_h)
            .auto_shrink([false, false])
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
            .show(&mut body, |ui| match app.picker_mode {
                PickerMode::Champions => champion_picker(app, ui, clip_bottom),
                PickerMode::Items => item_picker(app, ui, clip_bottom),
            });
    }
    child.add_space(8.0);

    let filtered = match app.picker_mode {
        PickerMode::Champions => {
            let query = app.search.trim().to_lowercase();
            app.data
                .champions
                .iter()
                .filter(|c| !c.hidden)
                .filter(|c| app.cost_filter.map(|cost| c.cost == cost).unwrap_or(true))
                .filter(|c| {
                    app.type_filter
                        .as_ref()
                        .map(|slug| c.traits.contains(slug))
                        .unwrap_or(true)
                })
                .filter(|c| {
                    query.is_empty()
                        || c.name.to_lowercase().contains(&query)
                        || c.traits.iter().any(|slug| {
                            app.data
                                .trait_by_slug(slug)
                                .map(|t| t.name.to_lowercase().contains(&query))
                                .unwrap_or(false)
                        })
                })
                .count()
        }
        PickerMode::Items => {
            let query = app.search.trim().to_lowercase();
            app.data
                .items
                .iter()
                .filter(|item| app.item_category.is_empty() || item.category == app.item_category)
                .filter(|item| {
                    query.is_empty()
                        || item.name.to_lowercase().contains(&query)
                        || item.description.to_lowercase().contains(&query)
                })
                .count()
        }
    };

    let (foot, _) = child.allocate_exact_size(Vec2::new(content_w, 18.0), Sense::hover());
    let left = match app.picker_mode {
        PickerMode::Champions => {
            format!("{filtered} de {visible_champions} campeones · agrupados por coste")
        }
        PickerMode::Items => format!("{filtered} de {items_count} objetos"),
    };
    let right = match app.picker_mode {
        PickerMode::Champions => format!("{types} tipos"),
        PickerMode::Items => "componentes y completos".to_string(),
    };
    let screen_bottom = child.ctx().viewport_rect().bottom();
    let fg = child
        .ctx()
        .layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::new("picker_foot_band"),
        ))
        .with_clip_rect(Rect::from_min_max(
            Pos2::new(rect.left(), rect.top()),
            Pos2::new(rect.right(), screen_bottom),
        ));
    fg.rect_filled(
        Rect::from_min_max(
            Pos2::new(rect.left(), body_bottom - 10.0),
            Pos2::new(rect.right(), rect.bottom()),
        ),
        CornerRadius::ZERO,
        Color32::from_rgb(23, 28, 36),
    );
    fg.rect_filled(
        Rect::from_min_max(
            Pos2::new(rect.left(), rect.bottom()),
            Pos2::new(rect.right(), screen_bottom),
        ),
        CornerRadius::ZERO,
        BODY,
    );
    fg.rect_stroke(
        rect,
        CornerRadius::same(18),
        Stroke::new(1.0, Color32::from_rgb(37, 43, 54)),
        StrokeKind::Inside,
    );
    fg.text(
        Pos2::new(foot.left(), foot.center().y),
        Align2::LEFT_CENTER,
        left,
        FontId::proportional(9.0),
        MUTED_2,
    );
    fg.text(
        Pos2::new(foot.right(), foot.center().y),
        Align2::RIGHT_CENTER,
        right,
        FontId::proportional(9.0),
        MUTED_2,
    );
}

fn picker_tabs(app: &mut Shared, ui: &mut Ui, rect: Rect) {
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(9), INPUT);
    painter.rect_stroke(
        rect,
        CornerRadius::same(9),
        Stroke::new(1.0, BORDER),
        StrokeKind::Inside,
    );
    let seg_w = (rect.width() - 4.0) / 2.0;
    for (index, (label, mode)) in [
        ("Campeones", PickerMode::Champions),
        ("Objetos", PickerMode::Items),
    ]
    .iter()
    .enumerate()
    {
        let seg = Rect::from_min_size(
            Pos2::new(rect.left() + 2.0 + seg_w * index as f32, rect.top() + 2.0),
            Vec2::new(seg_w, rect.height() - 4.0),
        );
        let response = ui.interact(seg, ui.id().with(("picker_tab", index)), Sense::click());
        let selected = app.picker_mode == *mode;
        if selected {
            painter.rect_filled(seg, CornerRadius::same(7), GOLD);
        }
        painter.text(
            seg.center(),
            Align2::CENTER_CENTER,
            *label,
            bold(9.5),
            if selected {
                GOLD_DEEP
            } else if response.hovered() {
                TEXT_SOFT
            } else {
                MUTED
            },
        );
        if response.clicked() {
            app.picker_mode = *mode;
        }
    }
}

fn picker_search(app: &mut Shared, ui: &mut Ui, rect: Rect) {
    let painter = ui.painter().clone();
    painter.rect_filled(rect, CornerRadius::same(9), INPUT);
    painter.rect_stroke(
        rect,
        CornerRadius::same(9),
        Stroke::new(1.0, BORDER),
        StrokeKind::Inside,
    );
    magnifier(
        &painter,
        Pos2::new(rect.left() + 12.0, rect.center().y),
        MUTED_2,
    );

    let edit_rect = Rect::from_min_max(
        Pos2::new(rect.left() + 24.0, rect.top() + 2.0),
        Pos2::new(rect.right() - 8.0, rect.bottom() - 2.0),
    );
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(edit_rect)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    let hint = match app.picker_mode {
        PickerMode::Champions => "Buscar campeón",
        PickerMode::Items => "Buscar objeto",
    };
    child.add(
        egui::TextEdit::singleline(&mut app.search)
            .frame(egui::Frame::NONE)
            .font(FontId::proportional(9.5))
            .hint_text(hint)
            .margin(Margin::ZERO)
            .desired_width(edit_rect.width()),
    );
}

fn picker_filter(app: &mut Shared, ui: &mut Ui, rect: Rect) {
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    match app.picker_mode {
        PickerMode::Champions => {
            let selected = app
                .type_filter
                .as_deref()
                .and_then(|slug| app.data.trait_by_slug(slug))
                .map(|tr| tr.name.clone())
                .unwrap_or_else(|| "Todos los tipos".to_string());
            egui::ComboBox::from_id_salt("type_filter")
                .width((rect.width() - 34.0).max(80.0))
                .selected_text(RichText::new(selected).size(9.5))
                .show_ui(&mut child, |ui| {
                    if ui
                        .selectable_label(app.type_filter.is_none(), "Todos los tipos")
                        .clicked()
                    {
                        app.type_filter = None;
                    }
                    for tr in &app.data.traits {
                        if ui
                            .selectable_label(
                                app.type_filter.as_deref() == Some(&tr.slug),
                                &tr.name,
                            )
                            .clicked()
                        {
                            app.type_filter = Some(tr.slug.clone());
                        }
                    }
                });
        }
        PickerMode::Items => {
            let selected = match app.item_category.as_str() {
                "" => "Todos",
                "component" => "Componentes",
                "completed" => "Completos",
                "emblem" => "Emblemas",
                "artifact" => "Artefactos",
                _ => "Todos",
            };
            egui::ComboBox::from_id_salt("item_category")
                .width((rect.width() - 16.0).max(80.0))
                .selected_text(RichText::new(selected).size(9.5))
                .show_ui(&mut child, |ui| {
                    for (value, label) in [
                        ("", "Todos"),
                        ("component", "Componentes"),
                        ("completed", "Completos"),
                        ("emblem", "Emblemas"),
                        ("artifact", "Artefactos"),
                    ] {
                        if ui
                            .selectable_label(app.item_category == value, label)
                            .clicked()
                        {
                            app.item_category = value.to_string();
                        }
                    }
                });
        }
    }
}

fn champion_picker(app: &mut Shared, ui: &mut Ui, clip_bottom: f32) {
    let data: &'static crate::data::Data = app.data;
    let query = app.search.trim().to_lowercase();
    let cost_filter = app.cost_filter;
    let type_filter = app.type_filter.clone();
    let mut champions: Vec<&'static crate::data::Champion> = data
        .champions
        .iter()
        .filter(|champ| !champ.hidden)
        .filter(|champ| cost_filter.map(|c| champ.cost == c).unwrap_or(true))
        .filter(|champ| {
            type_filter
                .as_ref()
                .map(|slug| champ.traits.contains(slug))
                .unwrap_or(true)
        })
        .filter(|champ| {
            if query.is_empty() {
                return true;
            }
            champ.name.to_lowercase().contains(&query)
                || champ.traits.iter().any(|slug| {
                    data.trait_by_slug(slug)
                        .map(|t| t.name.to_lowercase().contains(&query))
                        .unwrap_or(false)
                })
        })
        .collect();
    champions.sort_by(|a, b| a.cost.cmp(&b.cost).then_with(|| a.name.cmp(&b.name)));

    if champions.is_empty() {
        ui.add_space(10.0);
        ui.label(
            RichText::new("Sin campeones con ese filtro.")
                .size(10.0)
                .color(MUTED),
        );
        return;
    }

    let width = ui.available_width();
    let columns = (((width + 8.0) / 76.0).floor() as usize).max(1);
    let costs: Vec<u8> = {
        let mut values: Vec<u8> = champions.iter().map(|c| c.cost).collect();
        values.sort_unstable();
        values.dedup();
        values
    };

    for cost in costs {
        let group: Vec<&'static crate::data::Champion> = champions
            .iter()
            .copied()
            .filter(|c| c.cost == cost)
            .collect();
        cost_group(app, ui, cost, &group, columns, clip_bottom);
    }
}

fn cost_group(
    app: &mut Shared,
    ui: &mut Ui,
    cost: u8,
    champions: &[&'static crate::data::Champion],
    columns: usize,
    clip_bottom: f32,
) {
    let width = ui.available_width();
    let (header, _) = ui.allocate_exact_size(Vec2::new(width, 18.0), Sense::hover());
    if ui.is_rect_visible(header) && header.top() < clip_bottom {
        let clip = ui.clip_rect();
        let painter = ui.painter().with_clip_rect(Rect::from_min_max(
            clip.min,
            Pos2::new(clip.max.x, clip_bottom.min(clip.max.y)),
        ));
        painter.circle_filled(
            Pos2::new(header.left() + 8.0, header.center().y),
            8.0,
            cost_color(cost),
        );
        painter.text(
            Pos2::new(header.left() + 8.0, header.center().y),
            Align2::CENTER_CENTER,
            cost.to_string(),
            FontId::proportional(8.5),
            GOLD_DEEP,
        );
        painter.text(
            Pos2::new(header.left() + 24.0, header.center().y),
            Align2::LEFT_CENTER,
            format!("COSTE {cost}"),
            bold(10.0),
            TEXT_SOFT,
        );
        painter.text(
            Pos2::new(header.right(), header.center().y),
            Align2::RIGHT_CENTER,
            format!("{} campeones", champions.len()),
            FontId::proportional(9.0),
            MUTED_2,
        );
    }
    ui.add_space(4.0);

    egui::Grid::new(("cost_grid", cost))
        .num_columns(columns)
        .spacing([8.0, 4.0])
        .show(ui, |ui| {
            for (index, champ) in champions.iter().enumerate() {
                champion_card(app, ui, champ, clip_bottom);
                if (index + 1) % columns == 0 {
                    ui.end_row();
                }
            }
        });
    ui.add_space(10.0);
}

fn champion_card(app: &mut Shared, ui: &mut Ui, champ: &crate::data::Champion, clip_bottom: f32) {
    let size = Vec2::new(68.0, 80.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click_and_drag());
    if !ui.is_rect_visible(rect) || rect.top() >= clip_bottom {
        return;
    }
    let color = cost_color(champ.cost);
    let modal_open = app.modal_open();
    let hovered = response.hovered() && !modal_open;
    let clip = ui.clip_rect();
    let painter = ui.painter().with_clip_rect(Rect::from_min_max(
        clip.min,
        Pos2::new(clip.max.x, clip_bottom.min(clip.max.y)),
    ));
    painter.rect_filled(
        rect,
        CornerRadius::same(9),
        if hovered {
            Color32::from_rgb(20, 24, 33)
        } else {
            Color32::TRANSPARENT
        },
    );
    painter.rect_stroke(
        rect,
        CornerRadius::same(9),
        Stroke::new(1.0, if hovered { alpha(color, 190) } else { BORDER }),
        StrokeKind::Inside,
    );

    let portrait = Rect::from_min_size(rect.left_top() + Vec2::new(11.0, 5.0), Vec2::splat(46.0));
    painter.rect_filled(portrait, CornerRadius::same(7), alpha(color, 30));
    if let Some(texture) = app.assets.champion(ui.ctx(), &champ.slug) {
        painter.image(
            texture.id(),
            portrait,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
    } else {
        painter.rect_filled(portrait, CornerRadius::same(7), color);
        painter.text(
            portrait.center(),
            Align2::CENTER_CENTER,
            initials(&champ.name),
            bold(14.0),
            Color32::WHITE,
        );
    }
    if champ.unlock.is_some() {
        let badge = Rect::from_min_size(rect.left_top() + Vec2::new(4.0, 1.0), Vec2::splat(15.0));
        painter.rect_filled(badge, CornerRadius::same(5), Color32::from_rgb(23, 20, 14));
        painter.rect_stroke(
            badge,
            CornerRadius::same(5),
            Stroke::new(1.0, alpha(GOLD, 120)),
            StrokeKind::Inside,
        );
        draw_lock(
            &painter,
            badge.center(),
            9.0,
            GOLD_BRIGHT,
            Color32::from_rgb(23, 20, 14),
        );
    }
    let base = if hovered {
        Color32::from_rgb(20, 24, 33)
    } else {
        CARD
    };
    round_corners(
        &painter,
        portrait,
        7.0,
        crate::hex::mix(base, color, 0.12),
    );
    painter.rect_stroke(
        portrait,
        CornerRadius::same(7),
        Stroke::new(1.0, alpha(color, 130)),
        StrokeKind::Inside,
    );
    painter.text(
        Pos2::new(rect.center().x, rect.bottom() - 5.0),
        Align2::CENTER_BOTTOM,
        clip_text(&champ.name, 12),
        bold(9.0),
        if hovered {
            TEXT
        } else {
            Color32::from_rgb(213, 218, 227)
        },
    );

    if response.clicked() {
        app.place_champion(&champ.slug, app.selected);
    }
    if response.drag_started() {
        app.drag = Some(Drag::Champion(champ.slug.clone()));
    }
    let trait_names = champ
        .traits
        .iter()
        .filter_map(|slug| app.data.trait_by_slug(slug).map(|t| t.name.clone()))
        .collect::<Vec<_>>()
        .join(" · ");
    let tooltip = match champ
        .unlock
        .as_deref()
        .map(str::trim)
        .filter(|text| !text.is_empty())
    {
        Some(unlock) => format!(
            "{} · {}g\n{}\n\nDesbloqueo: {}",
            champ.name, champ.cost, trait_names, unlock
        ),
        None => format!("{} · {}g\n{}", champ.name, champ.cost, trait_names),
    };
    if !modal_open {
        response.on_hover_text(tooltip);
    }
}

fn draw_lock(painter: &egui::Painter, center: Pos2, size: f32, color: Color32, hole: Color32) {
    let body = Rect::from_center_size(
        center + Vec2::new(0.0, size * 0.18),
        Vec2::new(size * 0.66, size * 0.52),
    );
    let radius = size * 0.24;
    let shackle_center = Pos2::new(center.x, center.y - size * 0.02);
    let mut points = Vec::new();
    for step in 0..=12 {
        let angle = std::f32::consts::PI + std::f32::consts::PI * (step as f32 / 12.0);
        points.push(Pos2::new(
            shackle_center.x + angle.cos() * radius,
            shackle_center.y + angle.sin() * radius,
        ));
    }
    painter.add(egui::Shape::line(points, Stroke::new(size * 0.14, color)));
    painter.rect_filled(body, CornerRadius::same(2), color);
    painter.circle_filled(
        Pos2::new(center.x, body.center().y),
        (size * 0.08).max(1.0),
        hole,
    );
}

fn item_picker(app: &mut Shared, ui: &mut Ui, clip_bottom: f32) {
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

    if items.is_empty() {
        ui.add_space(10.0);
        ui.label(
            RichText::new("Sin objetos con ese filtro.")
                .size(10.0)
                .color(MUTED),
        );
        return;
    }

    let width = ui.available_width();
    let columns = (((width + 8.0) / 76.0).floor() as usize).max(1);
    egui::Grid::new("item_grid")
        .num_columns(columns)
        .spacing([8.0, 4.0])
        .show(ui, |ui| {
            for (index, item) in items.iter().enumerate() {
                item_card(app, ui, item, clip_bottom);
                if (index + 1) % columns == 0 {
                    ui.end_row();
                }
            }
        });
}

fn item_card(app: &mut Shared, ui: &mut Ui, item: &crate::data::Item, clip_bottom: f32) {
    let size = Vec2::new(68.0, 80.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click_and_drag());
    if !ui.is_rect_visible(rect) || rect.top() >= clip_bottom {
        return;
    }
    let modal_open = app.modal_open();
    let hovered = response.hovered() && !modal_open;
    let clip = ui.clip_rect();
    let painter = ui.painter().with_clip_rect(Rect::from_min_max(
        clip.min,
        Pos2::new(clip.max.x, clip_bottom.min(clip.max.y)),
    ));
    painter.rect_filled(
        rect,
        CornerRadius::same(9),
        if hovered {
            Color32::from_rgb(20, 24, 33)
        } else {
            Color32::TRANSPARENT
        },
    );
    painter.rect_stroke(
        rect,
        CornerRadius::same(9),
        Stroke::new(1.0, if hovered { alpha(GOLD, 160) } else { BORDER }),
        StrokeKind::Inside,
    );
    let icon_rect = Rect::from_min_size(rect.left_top() + Vec2::new(11.0, 5.0), Vec2::splat(46.0));
    painter.rect_filled(icon_rect, CornerRadius::same(7), CARD_2);
    if let Some(texture) = app.assets.item(ui.ctx(), &item.slug) {
        painter.image(
            texture.id(),
            icon_rect.shrink(4.0),
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
    }
    painter.text(
        Pos2::new(rect.center().x, rect.bottom() - 5.0),
        Align2::CENTER_BOTTOM,
        clip_text(&item.name, 12),
        bold(9.0),
        if hovered {
            TEXT
        } else {
            Color32::from_rgb(213, 218, 227)
        },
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
    let mut tooltip = item.name.clone();
    if !builds.is_empty() {
        tooltip.push_str(&format!("\n{builds}"));
    }
    if !item.description.is_empty() {
        tooltip.push_str(&format!("\n\n{}", item.description));
    }
    if !modal_open {
        response.on_hover_text(tooltip);
    }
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
        Drag::Item(slug) => app
            .data
            .item(slug)
            .map(|i| i.name.clone())
            .unwrap_or_default(),
        Drag::Unit(_) => "Mover".to_string(),
    };
    egui::Area::new(egui::Id::new("drag_ghost"))
        .fixed_pos(pointer + Vec2::new(16.0, 14.0))
        .interactable(false)
        .order(egui::Order::Tooltip)
        .show(ctx, |ui| {
            Frame::new()
                .fill(Color32::from_rgba_unmultiplied(20, 24, 33, 240))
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
        .anchor(Align2::CENTER_TOP, Vec2::new(0.0, 62.0))
        .interactable(false)
        .order(egui::Order::Tooltip)
        .show(ctx, |ui| {
            Frame::new()
                .fill(Color32::from_rgba_unmultiplied(16, 20, 27, 245))
                .stroke(Stroke::new(
                    1.0,
                    if error {
                        alpha(RED, 160)
                    } else {
                        alpha(GOLD, 120)
                    },
                ))
                .corner_radius(CornerRadius::same(8))
                .inner_margin(Margin::symmetric(12, 7))
                .show(ui, |ui| {
                    ui.add(
                        egui::Label::new(RichText::new(message).size(11.5).color(if error {
                            RED
                        } else {
                            TEXT
                        }))
                        .wrap_mode(egui::TextWrapMode::Extend),
                    );
                });
        });
}

// ---------------------------------------------------------------- widgets

fn save_button(ui: &mut Ui) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(83.0, 36.0), Sense::click());
    let hovered = response.hovered();
    let painter = ui.painter();
    painter.rect_filled(
        rect,
        CornerRadius::same(10),
        if hovered { GOLD_BRIGHT } else { GOLD },
    );
    let c = Pos2::new(rect.left() + 17.0, rect.center().y);
    painter.line_segment(
        [c + Vec2::new(-3.5, 0.0), c + Vec2::new(-1.0, 3.0)],
        Stroke::new(1.5, GOLD_DEEP),
    );
    painter.line_segment(
        [c + Vec2::new(-1.0, 3.0), c + Vec2::new(4.0, -3.0)],
        Stroke::new(1.5, GOLD_DEEP),
    );
    painter.text(
        Pos2::new(rect.left() + 28.0, rect.center().y),
        Align2::LEFT_CENTER,
        "Guardar",
        bold(11.0),
        GOLD_DEEP,
    );
    response
}

fn small_icon(ui: &mut Ui, kind: &str, tooltip: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::click());
    let hovered = response.hovered();
    let painter = ui.painter();
    if hovered {
        painter.rect_filled(rect, CornerRadius::same(7), PANEL_3);
        painter.rect_stroke(
            rect,
            CornerRadius::same(7),
            Stroke::new(1.0, alpha(GOLD, 90)),
            StrokeKind::Inside,
        );
    }
    let color = match kind {
        "check" => {
            if hovered {
                GOLD_BRIGHT
            } else {
                GREEN
            }
        }
        "close" => {
            if hovered {
                RED
            } else {
                TEXT_SOFT
            }
        }
        _ => {
            if hovered {
                GOLD_BRIGHT
            } else {
                TEXT_SOFT
            }
        }
    };
    let c = rect.center();
    match kind {
        "edit" => {
            // Solid pencil pointing up-right.
            let dir = Vec2::new(0.7071, -0.7071);
            let nrm = Vec2::new(0.7071, 0.7071);
            let len = 4.6;
            let wide = 2.15;
            let tip = c + dir * (len + 2.6);
            let shoulder = c + dir * (len - 0.6);
            let tail = c - dir * (len + 1.2);
            let s1 = shoulder + nrm * wide;
            let s2 = shoulder - nrm * wide;
            let t1 = tail + nrm * wide;
            let t2 = tail - nrm * wide;
            ui.painter().add(egui::Shape::convex_polygon(
                vec![tip, s1, t1, t2, s2],
                color,
                Stroke::NONE,
            ));
            // Eraser band near the tail.
            let band = tail + dir * 2.0;
            ui.painter().line_segment(
                [band + nrm * wide, band - nrm * wide],
                Stroke::new(1.0, alpha(BODY, 200)),
            );
        }
        "check" => {
            painter.line_segment(
                [
                    Pos2::new(c.x - 4.0, c.y),
                    Pos2::new(c.x - 1.0, c.y + 3.0),
                ],
                Stroke::new(1.5, color),
            );
            painter.line_segment(
                [
                    Pos2::new(c.x - 1.0, c.y + 3.0),
                    Pos2::new(c.x + 4.0, c.y - 3.0),
                ],
                Stroke::new(1.5, color),
            );
        }
        _ => {
            painter.line_segment(
                [
                    Pos2::new(c.x - 3.0, c.y - 3.0),
                    Pos2::new(c.x + 3.0, c.y + 3.0),
                ],
                Stroke::new(1.5, color),
            );
            painter.line_segment(
                [
                    Pos2::new(c.x + 3.0, c.y - 3.0),
                    Pos2::new(c.x - 3.0, c.y + 3.0),
                ],
                Stroke::new(1.5, color),
            );
        }
    }
    response.on_hover_text(tooltip)
}

fn overlay_button(ui: &mut Ui) -> Response {
    let font = bold(10.5);
    let text_w = ui
        .painter()
        .layout_no_wrap("Overlay".to_owned(), font.clone(), GOLD)
        .size()
        .x;
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(44.0 + text_w, 36.0), Sense::click());
    let hovered = response.hovered();
    let painter = ui.painter();
    painter.rect_filled(
        rect,
        CornerRadius::same(10),
        if hovered {
            CARD_ACTIVE
        } else {
            Color32::from_rgb(23, 26, 31)
        },
    );
    painter.rect_stroke(
        rect,
        CornerRadius::same(10),
        Stroke::new(
            1.0,
            if hovered {
                alpha(GOLD, 110)
            } else {
                Color32::from_rgb(38, 42, 49)
            },
        ),
        StrokeKind::Inside,
    );
    let color = if hovered { GOLD_BRIGHT } else { GOLD };
    let c = Pos2::new(rect.left() + 18.0, rect.center().y);
    painter.rect_stroke(
        Rect::from_center_size(c + Vec2::new(-1.5, 0.0), Vec2::new(12.0, 9.0)),
        CornerRadius::same(2),
        Stroke::new(1.2, color),
        StrokeKind::Inside,
    );
    painter.rect_filled(
        Rect::from_center_size(c + Vec2::new(1.2, 1.6), Vec2::new(4.6, 3.2)),
        CornerRadius::same(1),
        color,
    );
    painter.text(
        Pos2::new(rect.left() + 30.0, rect.center().y),
        Align2::LEFT_CENTER,
        "Overlay",
        font,
        color,
    );
    response.on_hover_text("Mostrar u ocultar el overlay")
}

fn icon_button(ui: &mut Ui, kind: &str, tooltip: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::click());
    let hovered = response.hovered();
    let painter = ui.painter();
    painter.rect_filled(
        rect,
        CornerRadius::same(10),
        if hovered {
            CARD_ACTIVE
        } else {
            Color32::from_rgb(23, 26, 31)
        },
    );
    painter.rect_stroke(
        rect,
        CornerRadius::same(10),
        Stroke::new(
            1.0,
            if hovered {
                if kind == "delete" {
                    alpha(RED, 140)
                } else {
                    alpha(GOLD, 110)
                }
            } else {
                Color32::from_rgb(38, 42, 49)
            },
        ),
        StrokeKind::Inside,
    );
    let color = if kind == "delete" {
        if hovered {
            Color32::from_rgb(255, 120, 120)
        } else {
            RED
        }
    } else if hovered {
        GOLD_BRIGHT
    } else {
        MUTED
    };
    match kind {
        "import" => {
            let c = rect.center();
            painter.line_segment(
                [Pos2::new(c.x, c.y - 6.0), Pos2::new(c.x, c.y + 5.0)],
                Stroke::new(1.4, color),
            );
            painter.line_segment(
                [Pos2::new(c.x - 3.5, c.y + 1.5), Pos2::new(c.x, c.y + 5.0)],
                Stroke::new(1.4, color),
            );
            painter.line_segment(
                [Pos2::new(c.x + 3.5, c.y + 1.5), Pos2::new(c.x, c.y + 5.0)],
                Stroke::new(1.4, color),
            );
            painter.line_segment(
                [
                    Pos2::new(c.x - 6.0, c.y + 7.0),
                    Pos2::new(c.x + 6.0, c.y + 7.0),
                ],
                Stroke::new(1.4, color),
            );
        }
        "export" => {
            let c = rect.center();
            painter.line_segment(
                [Pos2::new(c.x, c.y - 5.0), Pos2::new(c.x, c.y + 6.0)],
                Stroke::new(1.4, color),
            );
            painter.line_segment(
                [Pos2::new(c.x - 3.5, c.y - 1.5), Pos2::new(c.x, c.y - 5.0)],
                Stroke::new(1.4, color),
            );
            painter.line_segment(
                [Pos2::new(c.x + 3.5, c.y - 1.5), Pos2::new(c.x, c.y - 5.0)],
                Stroke::new(1.4, color),
            );
            painter.line_segment(
                [
                    Pos2::new(c.x - 6.0, c.y - 7.0),
                    Pos2::new(c.x + 6.0, c.y - 7.0),
                ],
                Stroke::new(1.4, color),
            );
        }
        "overlay" => {
            let c = rect.center();
            painter.rect_stroke(
                Rect::from_center_size(c + Vec2::new(-1.5, 0.0), Vec2::new(12.0, 9.0)),
                CornerRadius::same(2),
                Stroke::new(1.2, color),
                StrokeKind::Inside,
            );
            painter.rect_filled(
                Rect::from_center_size(c + Vec2::new(1.2, 1.6), Vec2::new(4.6, 3.2)),
                CornerRadius::same(1),
                color,
            );
        }
        "code" => {
            // Angle brackets with a slash: import / copy team planner code.
            let c = rect.center();
            let stroke = Stroke::new(1.4, color);
            painter.line_segment(
                [Pos2::new(c.x - 4.2, c.y - 4.6), Pos2::new(c.x - 8.0, c.y)],
                stroke,
            );
            painter.line_segment(
                [Pos2::new(c.x - 8.0, c.y), Pos2::new(c.x - 4.2, c.y + 4.6)],
                stroke,
            );
            painter.line_segment(
                [Pos2::new(c.x + 4.2, c.y - 4.6), Pos2::new(c.x + 8.0, c.y)],
                stroke,
            );
            painter.line_segment(
                [Pos2::new(c.x + 8.0, c.y), Pos2::new(c.x + 4.2, c.y + 4.6)],
                stroke,
            );
            painter.line_segment(
                [Pos2::new(c.x + 1.8, c.y - 6.0), Pos2::new(c.x - 1.8, c.y + 6.0)],
                stroke,
            );
        }
        "delete" => {
            let c = rect.center();
            painter.line_segment(
                [
                    Pos2::new(c.x - 6.0, c.y - 4.0),
                    Pos2::new(c.x + 6.0, c.y - 4.0),
                ],
                Stroke::new(1.3, color),
            );
            painter.line_segment(
                [
                    Pos2::new(c.x - 2.2, c.y - 6.2),
                    Pos2::new(c.x + 2.2, c.y - 6.2),
                ],
                Stroke::new(1.3, color),
            );
            painter.rect_stroke(
                Rect::from_min_max(
                    Pos2::new(c.x - 4.4, c.y - 2.4),
                    Pos2::new(c.x + 4.4, c.y + 6.2),
                ),
                CornerRadius::same(2),
                Stroke::new(1.3, color),
                StrokeKind::Inside,
            );
            for dx in [-1.6, 0.0, 1.6] {
                painter.line_segment(
                    [
                        Pos2::new(c.x + dx, c.y - 0.4),
                        Pos2::new(c.x + dx, c.y + 4.2),
                    ],
                    Stroke::new(1.0, color),
                );
            }
        }
        _ => {
            let outer = Rect::from_center_size(rect.center(), Vec2::new(14.0, 12.0));
            painter.rect_stroke(
                outer,
                CornerRadius::same(2),
                Stroke::new(1.2, color),
                StrokeKind::Inside,
            );
            painter.line_segment(
                [
                    Pos2::new(outer.left() + 5.0, outer.top() + 1.0),
                    Pos2::new(outer.left() + 5.0, outer.bottom() - 1.0),
                ],
                Stroke::new(1.2, color),
            );
        }
    }
    response.on_hover_text(tooltip)
}

fn magnifier(painter: &egui::Painter, center: Pos2, color: Color32) {
    painter.circle_stroke(center - Vec2::new(1.0, 1.0), 3.4, Stroke::new(1.2, color));
    painter.line_segment(
        [center + Vec2::new(1.6, 1.6), center + Vec2::new(4.8, 4.8)],
        Stroke::new(1.2, color),
    );
}

fn chevron(painter: &egui::Painter, center: Pos2, color: Color32, points_left: bool) {
    let dir = if points_left { 1.0 } else { -1.0 };
    painter.line_segment(
        [
            Pos2::new(center.x + dir * 2.0, center.y - 6.0),
            Pos2::new(center.x - dir * 2.5, center.y),
        ],
        Stroke::new(1.6, color),
    );
    painter.line_segment(
        [
            Pos2::new(center.x - dir * 2.5, center.y),
            Pos2::new(center.x + dir * 2.0, center.y + 6.0),
        ],
        Stroke::new(1.6, color),
    );
}

pub fn ghost_button(ui: &mut Ui, text: &str) -> Response {
    ui.add(
        egui::Button::new(RichText::new(text).size(11.0).color(TEXT_SOFT))
            .fill(INPUT)
            .stroke(Stroke::new(1.0, BORDER))
            .corner_radius(CornerRadius::same(8))
            .min_size(Vec2::new(0.0, 28.0)),
    )
}

fn chip(ui: &mut Ui, text: &str, selected: bool) -> Response {
    ui.add(
        egui::Button::new(RichText::new(text).size(10.5).color(if selected {
            GOLD_BRIGHT
        } else {
            MUTED
        }))
        .fill(if selected { alpha(GOLD, 26) } else { INPUT })
        .stroke(Stroke::new(
            1.0,
            if selected { alpha(GOLD, 130) } else { BORDER },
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
