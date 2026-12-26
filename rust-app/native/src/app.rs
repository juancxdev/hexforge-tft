use crate::assets::Assets;
use crate::data::{self, Data};
use crate::model::{self, Comp, CompLevel, LevelVariant, State, Unit, VariantSwap};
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
    pub level_index: usize,
    /// Variant previewed on the active level (None = primary board).
    pub preview_variant: Option<usize>,
    pub overlay_open: bool,
    pub selected: Option<usize>,
    /// Cell of the board unit open in the configuration modal.
    pub unit_modal: Option<usize>,
    pub unit_item_search: String,
    pub unit_item_category: String,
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
    /// Level chooser dialog.
    pub add_level_open: bool,
    /// "Condición OP" dialog: champion of the final comp + key item.
    pub op_modal_open: bool,
    pub op_modal_champion: Option<String>,
    pub op_modal_item: Option<String>,
    pub op_modal_search: String,
    pub op_modal_category: String,
}

impl Shared {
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
        Self {
            data,
            saved: state.clone(),
            state,
            active,
            level_index: 0,
            preview_variant: None,
            overlay_open: std::env::var_os("HEXFORGE_SHOW_OVERLAY").is_some(),
            selected: None,
            unit_modal: None,
            unit_item_search: String::new(),
            unit_item_category: "completed".to_string(),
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
            add_level_open: false,
            op_modal_open: false,
            op_modal_champion: None,
            op_modal_item: None,
            op_modal_search: String::new(),
            op_modal_category: String::new(),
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

    pub fn level_ref(&self) -> &CompLevel {
        let comp = self.comp();
        let index = self.level_index.min(comp.levels.len().saturating_sub(1));
        &comp.levels[index]
    }

    pub fn level_mut(&mut self) -> &mut CompLevel {
        let active = self.active;
        let len = self.state.comps[active].levels.len();
        let index = self.level_index.min(len.saturating_sub(1));
        &mut self.state.comps[active].levels[index]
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

    pub fn set_level_index(&mut self, index: usize) {
        let len = self.comp().levels.len();
        if len == 0 {
            return;
        }
        let index = index.min(len - 1);
        if index != self.level_index {
            self.level_index = index;
            self.selected = None;
            self.preview_variant = None;
            self.unit_modal = None;
            self.op_modal_open = false;
        }
    }

    /// Adds a level (4..10) to the active comp. If it already exists it is
    /// only selected. The board starts copied from the nearest lower level so
    /// the player only edits the differences.
    pub fn add_level(&mut self, level: u8) {
        let level = level.clamp(model::MIN_LEVEL, model::MAX_LEVEL);
        self.cancel_rename();
        self.add_level_open = false;
        if let Some(index) = self
            .comp()
            .levels
            .iter()
            .position(|entry| entry.level == level)
        {
            self.set_level_index(index);
            return;
        }
        let source = self
            .comp()
            .levels
            .iter()
            .filter(|entry| entry.level < level)
            .max_by_key(|entry| entry.level)
            .map(|entry| {
                (
                    entry.board.clone(),
                    entry.variants.clone(),
                    entry.notes.clone(),
                    entry.op_condition.clone(),
                )
            });
        let mut new_level = CompLevel::new(level);
        if let Some((board, variants, notes, op_condition)) = source {
            new_level.board = board;
            new_level.variants = variants;
            new_level.notes = notes;
            new_level.op_condition = op_condition;
        }
        self.comp_mut().levels.push(new_level);
        self.comp_mut().levels.sort_by_key(|entry| entry.level);
        self.level_index = self
            .comp()
            .levels
            .iter()
            .position(|entry| entry.level == level)
            .unwrap_or(0);
        self.selected = None;
        self.preview_variant = None;
        self.unit_modal = None;
        self.op_modal_open = false;
        self.mark_dirty();
        self.toast(format!("Nivel {level} añadido"), false);
    }

    pub fn remove_level(&mut self, index: usize) {
        if self.comp().levels.len() <= 1 {
            self.toast("Debe quedar al menos un nivel", true);
            return;
        }
        if index >= self.comp().levels.len() {
            return;
        }
        let number = self.comp().levels[index].level;
        self.comp_mut().levels.remove(index);
        let len = self.comp().levels.len();
        self.level_index = self.level_index.min(len - 1);
        self.selected = None;
        self.preview_variant = None;
        self.unit_modal = None;
        self.op_modal_open = false;
        self.mark_dirty();
        self.toast(format!("Nivel {number} eliminado"), false);
    }

    fn active_variant_mut(&mut self) -> Option<&mut LevelVariant> {
        let variant = self.preview_variant?;
        let active = self.active;
        let len = self.state.comps[active].levels.len();
        let level = self.level_index.min(len.saturating_sub(1));
        self.state.comps[active]
            .levels
            .get_mut(level)
            .and_then(|entry| entry.variants.get_mut(variant))
    }

    pub fn add_variant(&mut self) {
        let len = self.comp().levels.len();
        let level = self.level_index.min(len.saturating_sub(1));
        if self.comp().levels[level].filled() == 0 {
            self.toast(
                "Añade campeones a la compo principal antes de crear variantes",
                true,
            );
            return;
        }
        let count = self.comp().levels[level].variants.len();
        self.comp_mut().levels[level].variants.push(LevelVariant {
            name: format!("Variante {}", count + 1),
            swaps: Vec::new(),
        });
        self.preview_variant = Some(count);
        self.selected = None;
        self.unit_modal = None;
        self.op_modal_open = false;
        self.mark_dirty();
        self.toast(
            "Variante añadida: elige una unidad del tablero y luego un campeón del banco para reemplazarla",
            false,
        );
    }

    pub fn remove_variant(&mut self, index: usize) {
        let len = self.comp().levels.len();
        let level = self.level_index.min(len.saturating_sub(1));
        let variants = &mut self.comp_mut().levels[level].variants;
        if index >= variants.len() {
            return;
        }
        variants.remove(index);
        self.preview_variant = match self.preview_variant {
            Some(current) if current == index => None,
            Some(current) if current > index => Some(current - 1),
            other => other,
        };
        self.mark_dirty();
        self.toast("Variante eliminada", false);
    }

    /// Replacement champion for `champion_slug` in the previewed variant.
    pub fn variant_swap_for(&self, champion_slug: &str) -> Option<String> {
        let variant = self.preview_variant?;
        self.level_ref()
            .variants
            .get(variant)?
            .swaps
            .iter()
            .find(|swap| swap.from == champion_slug)
            .map(|swap| swap.to.clone())
    }

    pub fn set_variant_swap(&mut self, from_slug: &str, to_slug: &str) {
        if from_slug == to_slug || self.data.champion(to_slug).is_none() {
            return;
        }
        let Some(swap) = self
            .active_variant_mut()
            .map(|variant| {
                if let Some(existing) = variant.swaps.iter_mut().find(|s| s.from == from_slug) {
                    if existing.to == to_slug {
                        return false;
                    }
                    existing.to = to_slug.to_string();
                } else {
                    variant.swaps.push(VariantSwap {
                        from: from_slug.to_string(),
                        to: to_slug.to_string(),
                    });
                }
                true
            })
        else {
            return;
        };
        if !swap {
            return;
        }
        self.mark_dirty();
        let from_name = self
            .data
            .champion(from_slug)
            .map(|c| c.name.clone())
            .unwrap_or_default();
        let to_name = self
            .data
            .champion(to_slug)
            .map(|c| c.name.clone())
            .unwrap_or_default();
        self.toast(format!("Variante: {from_name} → {to_name}"), false);
    }

    pub fn remove_variant_swap(&mut self, from_slug: &str) {
        let Some(variant) = self.active_variant_mut() else {
            return;
        };
        let before = variant.swaps.len();
        variant.swaps.retain(|swap| swap.from != from_slug);
        if variant.swaps.len() != before {
            self.mark_dirty();
        }
    }

    pub fn open_unit_modal(&mut self, index: usize) {
        if self
            .level_ref()
            .board
            .get(index)
            .map(|slot| slot.is_none())
            .unwrap_or(true)
        {
            return;
        }
        self.selected = Some(index);
        self.unit_modal = Some(index);
        self.unit_item_search.clear();
        self.unit_item_category = "completed".to_string();
    }

    /// True while any modal dialog is on screen; background widgets use it to
    /// avoid hover highlights/tooltips leaking above the dialog.
    pub fn modal_open(&self) -> bool {
        self.unit_modal.is_some()
            || self.add_level_open
            || self.code_dialog_open
            || self.sidebar_search_open
            || self.op_modal_open
    }

    /// Opens the "Condición OP" dialog pre-filled with the current level's data.
    pub fn open_op_modal(&mut self) {
        let current = self.level_ref().op_condition.clone();
        self.op_modal_champion = current.as_ref().map(|cond| cond.champion.clone());
        self.op_modal_item = current.as_ref().map(|cond| cond.item.clone());
        self.op_modal_search.clear();
        self.op_modal_category = String::new();
        self.op_modal_open = true;
    }

    pub fn close_op_modal(&mut self) {
        self.op_modal_open = false;
    }

    pub fn save_op_condition(&mut self) {
        let (Some(champion), Some(item)) =
            (self.op_modal_champion.clone(), self.op_modal_item.clone())
        else {
            self.toast("Elige un campeón y un objeto", true);
            return;
        };
        let Some(champ) = self.data.champion(&champion) else {
            return;
        };
        let label = self.data.item_label(&item);
        self.level_mut().op_condition = Some(model::OpCondition { champion, item });
        self.op_modal_open = false;
        self.mark_dirty();
        self.toast(format!("Condición OP: {} + {}", champ.name, label), false);
    }

    pub fn clear_op_condition(&mut self) {
        self.level_mut().op_condition = None;
        self.op_modal_open = false;
        self.op_modal_champion = None;
        self.op_modal_item = None;
        self.mark_dirty();
        self.toast("Condición OP eliminada", false);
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
        self.active = index;
        self.selected = None;
        self.drag = None;
        self.expanded_trait = None;
        self.preview_variant = None;
        self.unit_modal = None;
        self.add_level_open = false;
        self.op_modal_open = false;
        self.level_index = 0;
        let comp_id = self.state.comps[index].id.clone();
        self.state.settings.last_comp_id = Some(comp_id);
    }

    pub fn new_comp(&mut self) {
        self.cancel_rename();
        let comp = Comp::new("Nueva composición");
        self.state.comps.push(comp);
        self.active = self.state.comps.len() - 1;
        self.level_index = 0;
        self.preview_variant = None;
        self.unit_modal = None;
        self.op_modal_open = false;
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
        self.level_index = 0;
        self.preview_variant = None;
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
            self.level_index = 0;
            self.preview_variant = None;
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
        self.preview_variant = None;
        let len = self.comp().levels.len();
        self.level_index = self.level_index.min(len.saturating_sub(1));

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
        // While a variant is previewed, clicking a bank champion with a board
        // unit selected records a replacement for that variant.
        if self.preview_variant.is_some() {
            if let Some(index) = cell {
                if let Some(unit) = self
                    .level_ref()
                    .board
                    .get(index)
                    .and_then(|slot| slot.as_ref())
                {
                    let from = unit.champion_slug.clone();
                    self.set_variant_swap(&from, slug);
                    return;
                }
            }
        }
        let selected_empty = cell.filter(|index| {
            self.level_ref()
                .board
                .get(*index)
                .map(|slot| slot.is_none())
                .unwrap_or(false)
        });
        let target = selected_empty
            .or_else(|| self.level_ref().first_empty())
            .or(cell);
        let Some(index) = target else {
            self.toast("El tablero está lleno", true);
            return;
        };
        if index >= model::BOARD_SIZE {
            return;
        }
        let unit = Unit::new(slug, 2, &[]);
        self.level_mut().board[index] = Some(unit);
        self.selected = Some(index);
        self.mark_dirty();
        self.toast(format!("{} añadido", champ.name), false);
    }

    pub fn equip_item(&mut self, cell: Option<usize>, slug: &str) {
        let base = data::item_base(slug);
        let Some(item) = self.data.item(base) else {
            return;
        };
        let target = cell.or(self.selected);
        let Some(index) = target else {
            self.toast("Selecciona un campeón del tablero", true);
            return;
        };
        let (count, duplicated_artifact) = match self
            .level_ref()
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
                item.category == "artifact"
                    && unit.items.iter().any(|entry| entry == base),
            ),
        };
        if count >= 3 {
            self.toast("Ese campeón ya tiene 3 items", true);
            return;
        }
        if duplicated_artifact {
            self.toast("Ese artefacto ya está equipado", true);
            return;
        }
        let Some(unit) = self
            .level_mut()
            .board
            .get_mut(index)
            .and_then(|slot| slot.as_mut())
        else {
            return;
        };
        unit.items.push(base.to_string());
        self.selected = Some(index);
        self.mark_dirty();
        self.toast(format!("{} equipado", item.name), false);
    }

    /// Flips an equipped item between its normal and Radiant versions.
    pub fn toggle_radiant(&mut self, index: usize, slot: usize) {
        let Some(slug) = self
            .level_ref()
            .board
            .get(index)
            .and_then(|slot_unit| slot_unit.as_ref())
            .and_then(|unit| unit.items.get(slot))
            .cloned()
        else {
            return;
        };
        let base = data::item_base(&slug).to_string();
        if !self.data.can_be_radiant(&base) {
            return;
        }
        let radiant = !data::is_radiant_item(&slug);
        let target = if radiant {
            data::radiant_item(&base)
        } else {
            base.clone()
        };
        if radiant {
            let duplicate = self
                .level_ref()
                .board
                .get(index)
                .and_then(|slot_unit| slot_unit.as_ref())
                .map(|unit| {
                    unit.items
                        .iter()
                        .enumerate()
                        .any(|(other, entry)| other != slot && entry == &target)
                })
                .unwrap_or(false);
            if duplicate {
                self.toast("Ese objeto radiante ya está equipado", true);
                return;
            }
        }
        if let Some(unit) = self
            .level_mut()
            .board
            .get_mut(index)
            .and_then(|slot_unit| slot_unit.as_mut())
        {
            if let Some(entry) = unit.items.get_mut(slot) {
                *entry = target;
            }
        }
        self.mark_dirty();
        let label = self.data.item_label(&data::radiant_item(&base));
        if radiant {
            self.toast(format!("{label} equipado"), false);
        } else {
            self.toast(format!("{} vuelve a ser normal", self.data.item_label(&base).split(" · ").last().unwrap_or("")), false);
        }
    }

    pub fn remove_item(&mut self, index: usize, slot: usize) {
        let mut removed = false;
        if let Some(unit) = self
            .level_mut()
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
        let mut taken: Option<Unit> = None;
        if let Some(slot) = self.level_mut().board.get_mut(index) {
            taken = slot.take();
        }
        if let Some(unit) = taken {
            if self.unit_modal == Some(index) {
                self.unit_modal = None;
            }
            // Variant swaps that pointed at this champion no longer apply.
            for variant in &mut self.level_mut().variants {
                variant.swaps.retain(|swap| swap.from != unit.champion_slug);
            }
            if self.selected == Some(index) {
                self.selected = None;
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
            .level_mut()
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
    pub fn clear_level(&mut self) {
        let level = self.level_mut();
        level.board = model::empty_board();
        for variant in &mut level.variants {
            variant.swaps.clear();
        }
        self.selected = None;
        self.mark_dirty();
        self.toast("Nivel limpiado", false);
    }

    /// Imports a TFT team planner code (e.g. `0240e...TFTSet19`).
    /// `as_new_comp` creates a composition with the decoded champions; otherwise
    /// the missing champions are placed on the current level.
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
                comp.levels[0].board[index] = Some(Unit::new(slug, 2, &[]));
            }
            self.state.comps.push(comp);
            self.active = self.state.comps.len() - 1;
            self.level_index = 0;
            self.preview_variant = None;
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
        let board = &mut self.level_mut().board;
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
                "Esos campeones ya están en el nivel".to_string()
            });
        }
        self.mark_dirty();
        Ok(format!("{added} campeones añadidos al nivel"))
    }

    pub fn move_or_swap(&mut self, from: usize, to: usize) {
        if from == to || from >= model::BOARD_SIZE || to >= model::BOARD_SIZE {
            return;
        }
        let board = &mut self.level_mut().board;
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

    pub fn overlay_level_index(&self) -> usize {
        self.state.overlay_level_index(self.comp())
    }

    pub fn set_overlay_level_index(&mut self, index: usize) {
        let Some(entry) = self.comp().levels.get(index) else {
            return;
        };
        let level = entry.level;
        let comp_id = self.comp().id.clone();
        self.state.set_overlay_level(&comp_id, level);
        self.mark_dirty();
    }
}
