use crate::assets::Assets;
use crate::data::Data;
use crate::model::{self, Comp, Stage, StageId, State, Unit};
use std::collections::HashSet;
use std::time::Instant;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PickerMode {
    Champions,
    Items,
}

#[derive(Clone)]
pub enum Drag {
    Champion(String),
    Item(String),
    Unit(usize),
}

pub struct Toast {
    pub text: String,
    pub error: bool,
    pub at: Instant,
}

pub struct Shared {
    pub data: &'static Data,
    pub state: State,
    pub active: usize,
    pub stage: StageId,
    pub overlay_open: bool,
    pub selected: Option<usize>,
    pub picker_mode: PickerMode,
    pub search: String,
    pub cost_filter: Option<u8>,
    pub type_filter: Option<String>,
    pub item_category: String,
    pub lib_search: String,
    pub drag: Option<Drag>,
    pub hovered_cell: Option<usize>,
    pub expanded_trait: Option<String>,
    pub toast: Option<Toast>,
    pub assets: Assets,
    /// Any unsaved change in memory.
    pub dirty: bool,
    /// Compositions that differ from the persisted snapshot.
    pub dirty_ids: HashSet<String>,
    /// Last state written to disk: what a restart would load.
    pub saved: State,
    pub last_change: Option<Instant>,
    pub last_saved: Option<Instant>,
    pub overlay_settings: bool,
    pub sidebar_open: bool,
    pub right_panel_open: bool,
    pub sidebar_search_open: bool,
    /// Inline rename of the active composition.
    pub renaming: bool,
    pub rename_focus: bool,
    pub rename_backup: String,
    /// Team planner code dialog (import / copy).
    pub code_dialog_open: bool,
    pub code_input: String,
    pub code_focus: bool,
    /// Meta templates browser (guiadeparche).
    pub templates_open: bool,
    pub template_search: String,
    /// Comp guide modal for the active composition.
    pub guide_open: bool,
}

fn template_unit(data: &Data, champion: &str, star: u8, items: &[String]) -> Option<Unit> {
    if data.champion(champion).is_none() {
        return None;
    }
    let items: Vec<String> = items
        .iter()
        .filter(|slug| data.item(slug).is_some())
        .cloned()
        .collect();
    Some(Unit {
        champion_slug: champion.to_string(),
        star: star.clamp(1, 3),
        items,
        note: String::new(),
    })
}

fn fill_sequential(board: &mut [Option<Unit>], units: &[crate::data::TemplateUnit], data: &Data) {
    let mut cursor = 0usize;
    for entry in units {
        let Some(unit) = template_unit(data, &entry.champion, entry.star, &entry.items) else {
            continue;
        };
        while cursor < board.len() && board[cursor].is_some() {
            cursor += 1;
        }
        if cursor >= board.len() {
            break;
        }
        board[cursor] = Some(unit);
        cursor += 1;
    }
}

fn fill_placed(board: &mut [Option<Unit>], cells: &[crate::data::TemplateCell], data: &Data) {
    for cell in cells {
        let Some(unit) = template_unit(data, &cell.champion, cell.star, &cell.items) else {
            continue;
        };
        let row = (cell.row.saturating_sub(1) as usize).min(model::BOARD_ROWS - 1);
        let col = (cell.col.saturating_sub(1) as usize).min(model::BOARD_COLS - 1);
        let mut index = row * model::BOARD_COLS + col;
        if board[index].is_some() {
            match board.iter().position(|slot| slot.is_none()) {
                Some(free) => index = free,
                None => continue,
            }
        }
        board[index] = Some(unit);
    }
}

impl Shared {
    /// Creates a composition from a bundled meta template: boards for the
    /// three phases, level labels and the full guide (items, augments, etc.).
    pub fn new_comp_from_template(&mut self, template: &crate::data::CompTemplate) {
        self.cancel_rename();
        let mut comp = Comp::new(&template.name);
        comp.guide = Some(template.clone());

        let mut order: Vec<usize> = (0..template.levels.len()).collect();
        order.sort_by_key(|&i| {
            let level = &template.levels[i];
            (
                level.level.unwrap_or(0),
                level.stage.unwrap_or(0),
                level.round.unwrap_or(0),
            )
        });
        let levels: Vec<&crate::data::TemplateLevel> =
            order.iter().map(|&i| &template.levels[i]).collect();
        let round_label = |level: &crate::data::TemplateLevel| -> Option<String> {
            match (level.stage, level.round) {
                (Some(stage), Some(round)) => Some(format!("{stage}-{round}")),
                _ => None,
            }
        };

        if let Some(first) = levels.first() {
            fill_sequential(&mut comp.stages.early.board, &first.units, self.data);
            comp.stages.early.level = first.level;
            comp.stages.early.round = round_label(first);
        }
        if levels.len() >= 2 {
            let middle = levels[levels.len() / 2];
            fill_sequential(&mut comp.stages.mid.board, &middle.units, self.data);
            comp.stages.mid.level = middle.level;
            comp.stages.mid.round = round_label(middle);
        }
        if let Some(board) = template.boards.first() {
            fill_placed(&mut comp.stages.late.board, &board.cells, self.data);
        }
        if comp.stages.late.filled() == 0 {
            if let Some(last) = levels.last() {
                fill_sequential(&mut comp.stages.late.board, &last.units, self.data);
                comp.stages.late.level = last.level;
                comp.stages.late.round = round_label(last);
            }
        }

        self.state.comps.push(comp);
        self.active = self.state.comps.len() - 1;
        self.stage = StageId::Early;
        self.selected = None;
        self.drag = None;
        self.renaming = false;
        self.guide_open = false;
        self.mark_dirty();
        self.toast(format!("Plantilla aplicada: {}", template.name), false);
    }

    pub fn new() -> Self {
        let data = Data::get();
        let state = model::load_or_seed(data);
        let active = state
            .settings
            .last_comp_id
            .as_deref()
            .and_then(|id| state.comp_index(id))
            .unwrap_or(0)
            .min(state.comps.len().saturating_sub(1));
        let sidebar_open = state.settings.sidebar_open;
        let stage = match state.comps.get(active) {
            Some(comp) if comp.stages.late.filled() > 0 => StageId::Late,
            Some(comp) if comp.stages.mid.filled() > 0 => StageId::Mid,
            _ => StageId::Early,
        };
        Self {
            data,
            saved: state.clone(),
            state,
            active,
            stage,
            overlay_open: std::env::var_os("HEXFORGE_SHOW_OVERLAY").is_some(),
            selected: None,
            picker_mode: PickerMode::Champions,
            search: String::new(),
            cost_filter: None,
            type_filter: None,
            item_category: "completed".to_string(),
            lib_search: String::new(),
            drag: None,
            hovered_cell: None,
            expanded_trait: None,
            toast: None,
            assets: Assets::new(),
            dirty: false,
            dirty_ids: HashSet::new(),
            last_change: None,
            last_saved: None,
            overlay_settings: false,
            sidebar_open,
            right_panel_open: true,
            sidebar_search_open: false,
            renaming: false,
            rename_focus: false,
            rename_backup: String::new(),
            code_dialog_open: false,
            code_input: String::new(),
            code_focus: false,
            templates_open: false,
            template_search: String::new(),
            guide_open: false,
        }
    }

    pub fn set_sidebar_open(&mut self, open: bool) {
        if self.sidebar_open == open {
            return;
        }
        self.sidebar_open = open;
        self.state.settings.sidebar_open = open;
        self.dirty = true;
        self.last_change = Some(Instant::now());
    }

    pub fn comp(&self) -> &Comp {
        &self.state.comps[self.active]
    }

    pub fn comp_mut(&mut self) -> &mut Comp {
        let active = self.active;
        &mut self.state.comps[active]
    }

    pub fn stage_ref(&self) -> &Stage {
        self.comp().stages.get(self.stage)
    }

    pub fn stage_mut(&mut self) -> &mut Stage {
        let stage = self.stage;
        self.comp_mut().stages.get_mut(stage)
    }

    pub fn mark_dirty(&mut self) {
        self.dirty = true;
        self.last_change = Some(Instant::now());
        let id = self.comp().id.clone();
        self.dirty_ids.insert(id);
        let now = model::iso_now();
        self.comp_mut().updated_at = now;
    }

    pub fn comp_dirty(&self, index: usize) -> bool {
        self.state
            .comps
            .get(index)
            .map(|c| self.dirty_ids.contains(&c.id))
            .unwrap_or(false)
    }

    pub fn active_dirty(&self) -> bool {
        self.comp_dirty(self.active)
    }

    pub fn toast(&mut self, text: impl Into<String>, error: bool) {
        self.toast = Some(Toast {
            text: text.into(),
            error,
            at: Instant::now(),
        });
    }

    pub fn set_stage(&mut self, stage: StageId) {
        self.stage = stage;
        self.selected = None;
        self.inherit_stage_if_empty();
    }

    /// An untouched, empty stage takes the previous stage's board so the player
    /// does not have to re-enter the same units when moving to the next phase.
    fn inherit_stage_if_empty(&mut self) {
        let Some(comp) = self.state.comps.get(self.active) else {
            return;
        };
        let current = comp.stages.get(self.stage);
        if current.detached || current.filled() > 0 {
            return;
        }
        let order = StageId::all();
        let position = order.iter().position(|id| *id == self.stage).unwrap_or(0);
        let source = order[..position].iter().rev().find_map(|id| {
            let stage = comp.stages.get(*id);
            if stage.filled() > 0 {
                Some((*id, stage.board.clone()))
            } else {
                None
            }
        });
        if let Some((from, board)) = source {
            let target = self.state.comps[self.active].stages.get_mut(self.stage);
            target.board = board;
            self.toast(
                format!(
                    "Tablero heredado de {}",
                    crate::theme::stage_short(from.as_str())
                ),
                false,
            );
        }
    }

    /// Drops an in-progress inline rename and restores the stored name.
    fn cancel_rename(&mut self) {
        if self.renaming {
            self.renaming = false;
            if let Some(comp) = self.state.comps.get_mut(self.active) {
                comp.name = self.rename_backup.clone();
            }
        }
    }

    pub fn select_comp(&mut self, index: usize) {
        if index >= self.state.comps.len() {
            return;
        }
        self.cancel_rename();
        self.guide_open = false;
        self.active = index;
        self.selected = None;
        self.drag = None;
        self.expanded_trait = None;
        let comp = &self.state.comps[index];
        self.stage = if comp.stages.late.filled() > 0 {
            StageId::Late
        } else if comp.stages.mid.filled() > 0 {
            StageId::Mid
        } else {
            StageId::Early
        };
        self.state.settings.last_comp_id = Some(comp.id.clone());
    }

    pub fn new_comp(&mut self) {
        self.cancel_rename();
        let comp = Comp::new("Nueva composición");
        self.state.comps.push(comp);
        self.active = self.state.comps.len() - 1;
        self.stage = StageId::Early;
        self.selected = None;
        self.mark_dirty();
        self.toast("Composición creada", false);
    }

    #[allow(dead_code)]

    pub fn duplicate_comp(&mut self) {
        self.cancel_rename();
        let mut copy = self.comp().clone();
        copy.id = model::new_id("comp");
        copy.name = format!("{} (copia)", copy.name);
        copy.is_example = false;
        copy.created_at = model::iso_now();
        copy.updated_at = copy.created_at.clone();
        self.state.comps.push(copy);
        self.active = self.state.comps.len() - 1;
        self.selected = None;
        self.mark_dirty();
        self.toast("Composición duplicada", false);
    }

    #[allow(dead_code)]

    pub fn delete_comp(&mut self) {
        self.cancel_rename();
        if self.state.comps.len() <= 1 {
            let removed = self.state.comps.first().map(|c| c.id.clone());
            self.state.comps.clear();
            self.state.settings.last_comp_id = None;
            self.active = 0;
            self.stage = StageId::Early;
            self.selected = None;
            self.drag = None;
            self.expanded_trait = None;
            if let Some(id) = removed {
                self.dirty_ids.remove(&id);
                if self.saved.comps.iter().any(|c| c.id == id) {
                    self.saved.comps.clear();
                    self.saved.settings.last_comp_id = None;
                    if let Err(error) = model::save(&self.saved) {
                        self.toast(format!("No se pudo eliminar del disco: {error}"), true);
                        return;
                    }
                }
            }
            self.dirty = !self.dirty_ids.is_empty();
            self.toast("Composición eliminada", false);
            return;
        }
        let removed = self.state.comps[self.active].id.clone();
        self.state.comps.remove(self.active);
        self.active = self.active.min(self.state.comps.len() - 1);
        self.dirty_ids.remove(&removed);
        self.selected = None;

        // If the composition was already persisted, drop it from disk right
        // away so it does not come back on restart. Unsaved ones only exist in
        // memory, so nothing else is written.
        if self.saved.comps.iter().any(|c| c.id == removed) {
            self.saved.comps.retain(|c| c.id != removed);
            let active_id = self.comp().id.clone();
            self.saved.settings.last_comp_id = Some(active_id);
            if let Err(error) = model::save(&self.saved) {
                self.toast(format!("No se pudo eliminar del disco: {error}"), true);
                return;
            }
        }
        self.toast("Composición eliminada", false);
    }

    pub fn place_champion(&mut self, slug: &str, cell: Option<usize>) {
        let Some(champ) = self.data.champion(slug) else {
            return;
        };
        let selected_empty = cell.filter(|index| {
            self.stage_ref()
                .board
                .get(*index)
                .map(|slot| slot.is_none())
                .unwrap_or(false)
        });
        let target = selected_empty
            .or_else(|| self.stage_ref().first_empty())
            .or(cell);
        let Some(index) = target else {
            self.toast("El tablero está lleno", true);
            return;
        };
        if index >= model::BOARD_SIZE {
            return;
        }
        let unit = Unit::new(slug, 2, &[]);
        self.stage_mut().board[index] = Some(unit);
        self.selected = Some(index);
        self.mark_dirty();
        self.toast(format!("{} añadido", champ.name), false);
    }

    pub fn equip_item(&mut self, cell: Option<usize>, slug: &str) {
        let Some(item) = self.data.item(slug) else {
            return;
        };
        let target = cell.or(self.selected);
        let Some(index) = target else {
            self.toast("Selecciona un campeón del tablero", true);
            return;
        };
        let (count, duplicated) = match self
            .stage_ref()
            .board
            .get(index)
            .and_then(|slot| slot.as_ref())
        {
            None => {
                self.toast("Esa casilla está vacía", true);
                return;
            }
            Some(unit) => (
                unit.items.len(),
                unit.items.iter().any(|entry| entry == slug),
            ),
        };
        if count >= 3 {
            self.toast("Ese campeón ya tiene 3 items", true);
            return;
        }
        if duplicated {
            self.toast("Ese item ya está equipado", true);
            return;
        }
        let Some(unit) = self
            .stage_mut()
            .board
            .get_mut(index)
            .and_then(|slot| slot.as_mut())
        else {
            return;
        };
        unit.items.push(slug.to_string());
        self.selected = Some(index);
        self.mark_dirty();
        self.toast(format!("{} equipado", item.name), false);
    }

    pub fn remove_item(&mut self, index: usize, slot: usize) {
        let mut removed = false;
        if let Some(unit) = self
            .stage_mut()
            .board
            .get_mut(index)
            .and_then(|slot| slot.as_mut())
        {
            if slot < unit.items.len() {
                unit.items.remove(slot);
                removed = true;
            }
        }
        if removed {
            self.mark_dirty();
        }
    }

    pub fn remove_unit(&mut self, index: usize) {
        let mut removed = false;
        if let Some(slot) = self.stage_mut().board.get_mut(index) {
            removed = slot.take().is_some();
        }
        if removed {
            if self.selected == Some(index) {
                self.selected = None;
            }
            // Removing the last unit means the stage was emptied on purpose.
            if self.stage_ref().filled() == 0 {
                self.stage_mut().detached = true;
            }
            self.mark_dirty();
        }
    }

    pub fn set_star(&mut self, star: u8) {
        let Some(index) = self.selected else {
            return;
        };
        let mut changed = false;
        if let Some(unit) = self
            .stage_mut()
            .board
            .get_mut(index)
            .and_then(|slot| slot.as_mut())
        {
            unit.star = star.clamp(1, 3);
            changed = true;
        }
        if changed {
            self.mark_dirty();
        }
    }

    #[allow(dead_code)]

    pub fn copy_stage(&mut self, from: StageId) {
        if from == self.stage {
            return;
        }
        let source = self.comp().stages.get(from).board.clone();
        let stage = self.stage;
        let target = self.comp_mut().stages.get_mut(stage);
        target.board = source;
        self.selected = None;
        self.mark_dirty();
        self.toast(
            format!(
                "Tablero copiado desde {}",
                crate::theme::stage_short(from.as_str())
            ),
            false,
        );
    }

    #[allow(dead_code)]

    pub fn clear_stage(&mut self) {
        let stage = self.stage;
        let st = self.comp_mut().stages.get_mut(stage);
        st.board = model::empty_board();
        st.detached = true;
        self.selected = None;
        self.mark_dirty();
        self.toast("Etapa limpiada", false);
    }

    /// Imports a TFT team planner code (e.g. `0240e...TFTSet19`).
    /// `as_new_comp` creates a composition with the decoded champions; otherwise
    /// the missing champions are placed on the current stage.
    pub fn import_team_code(&mut self, raw: &str, as_new_comp: bool) -> Result<String, String> {
        let champions = self.data.decode_team_code(raw)?;
        let slugs: Vec<String> = champions.iter().map(|c| c.slug.clone()).collect();
        if as_new_comp {
            let carry = champions
                .iter()
                .max_by_key(|c| c.cost)
                .map(|c| c.name.clone())
                .unwrap_or_else(|| "equipo".to_string());
            let mut comp = Comp::new(&format!("Equipo {carry}"));
            for (index, slug) in slugs.iter().enumerate().take(model::BOARD_SIZE) {
                comp.stages.early.board[index] = Some(Unit::new(slug, 2, &[]));
            }
            self.state.comps.push(comp);
            self.active = self.state.comps.len() - 1;
            self.stage = StageId::Early;
            self.selected = None;
            self.drag = None;
            self.renaming = false;
            self.mark_dirty();
            return Ok(format!(
                "Composición importada: {} campeones",
                slugs.len()
            ));
        }
        let mut added = 0usize;
        let mut board_full = false;
        let board = &mut self.stage_mut().board;
        let existing: Vec<String> = board
            .iter()
            .flatten()
            .map(|unit| unit.champion_slug.clone())
            .collect();
        for slug in &slugs {
            if existing.contains(slug) {
                continue;
            }
            if let Some(cell) = board.iter().position(|slot| slot.is_none()) {
                board[cell] = Some(Unit::new(slug, 2, &[]));
                added += 1;
            } else {
                board_full = true;
                break;
            }
        }
        if added == 0 {
            return Err(if board_full {
                "El tablero está lleno".to_string()
            } else {
                "Esos campeones ya están en la etapa".to_string()
            });
        }
        self.stage_mut().detached = true;
        self.mark_dirty();
        Ok(format!("{added} campeones añadidos a la etapa"))
    }

    pub fn move_or_swap(&mut self, from: usize, to: usize) {
        if from == to || from >= model::BOARD_SIZE || to >= model::BOARD_SIZE {
            return;
        }
        let board = &mut self.stage_mut().board;
        let unit = board[from].take();
        let target = board[to].take();
        board[to] = unit;
        if target.is_some() {
            board[from] = target;
        }
        self.selected = Some(to);
        self.mark_dirty();
    }

    pub fn finish_drag(&mut self) {
        let Some(drag) = self.drag.clone() else {
            return;
        };
        let released = self.hovered_cell;
        if let Some(cell) = released {
            match drag {
                Drag::Champion(slug) => self.place_champion(&slug, Some(cell)),
                Drag::Item(slug) => self.equip_item(Some(cell), &slug),
                Drag::Unit(from) => self.move_or_swap(from, cell),
            }
        }
        self.drag = None;
    }

    pub fn overlay_stage(&self) -> StageId {
        self.state.overlay_stage(&self.comp().id)
    }

    pub fn set_overlay_stage(&mut self, stage: StageId) {
        let comp_id = self.comp().id.clone();
        self.state.set_overlay_stage(&comp_id, stage);
        self.mark_dirty();
    }
}
