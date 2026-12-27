use crate::data::Data;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

pub const BOARD_COLS: usize = 7;
pub const BOARD_ROWS: usize = 4;
pub const BOARD_SIZE: usize = BOARD_COLS * BOARD_ROWS;

static COUNTER: AtomicU32 = AtomicU32::new(0);

/// ---------------------------------------------------------------- units

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Unit {
    pub champion_slug: String,
    #[serde(default = "default_star")]
    pub star: u8,
    #[serde(default)]
    pub items: Vec<String>,
    #[serde(default)]
    pub note: String,
}

fn default_star() -> u8 {
    2
}

impl Unit {
    pub fn new(slug: &str, star: u8, items: &[&str]) -> Self {
        Self {
            champion_slug: slug.to_string(),
            star: star.clamp(1, 3),
            items: items.iter().map(|s| s.to_string()).collect(),
            note: String::new(),
        }
    }
}

pub const MIN_LEVEL: u8 = 4;
pub const MAX_LEVEL: u8 = 10;
pub const STATE_VERSION: u32 = 2;

/// Replacement of one champion by another inside a level variant.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct VariantSwap {
    pub from: String,
    pub to: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LevelVariant {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub swaps: Vec<VariantSwap>,
}

/// "OP condition": a champion of the comp plus the key item (artifact, emblem,
/// radiant item, etc.) that makes the composition OP.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct OpCondition {
    #[serde(default)]
    pub champion: String,
    #[serde(default)]
    pub item: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CompLevel {
    #[serde(default = "default_level")]
    pub level: u8,
    /// Stage where this level should be reached (e.g. "2-1").
    #[serde(default)]
    pub level_up: String,
    /// Average rerolls planned for this level (text, e.g. "2" or "2.5").
    #[serde(default)]
    pub rerolls: String,
    /// Short leveling-guide line for this level (shown in the overlay), e.g.
    /// "30+ oro · Slow roll para Jax, Nasus y Seraphine 3★".
    #[serde(default)]
    pub guide: String,
    #[serde(default = "empty_board")]
    pub board: Vec<Option<Unit>>,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub variants: Vec<LevelVariant>,
    /// Champion + key item that makes this level's comp OP.
    #[serde(default)]
    pub op_condition: Option<OpCondition>,
}

fn default_level() -> u8 {
    MIN_LEVEL
}

/// Typical stage at which each level is reached; used as the default value.
pub fn default_level_up(level: u8) -> &'static str {
    match level {
        4 => "2-1",
        5 => "2-5",
        6 => "3-2",
        7 => "3-5",
        8 => "4-2",
        9 => "5-1",
        10 => "6-1",
        _ => "",
    }
}

impl CompLevel {
    pub fn new(level: u8) -> Self {
        let level = level.clamp(MIN_LEVEL, MAX_LEVEL);
        Self {
            level,
            level_up: default_level_up(level).to_string(),
            rerolls: String::new(),
            guide: String::new(),
            board: empty_board(),
            notes: String::new(),
            variants: Vec::new(),
            op_condition: None,
        }
    }

    pub fn filled(&self) -> usize {
        self.board.iter().filter(|u| u.is_some()).count()
    }

    pub fn first_empty(&self) -> Option<usize> {
        self.board.iter().position(|u| u.is_none())
    }
}

pub fn empty_board() -> Vec<Option<Unit>> {
    vec![None; BOARD_SIZE]
}

/// ---------------------------------------------------------------- comps

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Comp {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub is_example: bool,
    #[serde(default)]
    pub created_at: String,
    #[serde(default)]
    pub updated_at: String,
    /// Level-by-level build (at least one level, sorted ascending).
    #[serde(default)]
    pub levels: Vec<CompLevel>,
}

impl Comp {
    pub fn new(name: &str) -> Self {
        let now = iso_now();
        Self {
            id: new_id("comp"),
            name: name.to_string(),
            notes: String::new(),
            is_example: false,
            created_at: now.clone(),
            updated_at: now,
            levels: vec![CompLevel::new(MIN_LEVEL)],
        }
    }

}

/// ---------------------------------------------------------------- settings & state

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    #[serde(default = "default_alpha")]
    pub overlay_alpha: f32,
    #[serde(default = "default_scale")]
    pub overlay_scale: f32,
    #[serde(default = "default_overlay_version")]
    pub overlay_ui_version: u32,
    #[serde(default)]
    pub overlay_level: HashMap<String, u8>,
    #[serde(default)]
    pub last_comp_id: Option<String>,
    #[serde(default = "default_true")]
    pub sidebar_open: bool,
}

fn default_alpha() -> f32 {
    0.58
}
fn default_scale() -> f32 {
    1.0
}
fn default_overlay_version() -> u32 {
    2
}
fn default_true() -> bool {
    true
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            overlay_alpha: default_alpha(),
            overlay_scale: default_scale(),
            overlay_ui_version: default_overlay_version(),
            overlay_level: HashMap::new(),
            last_comp_id: None,
            sidebar_open: true,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct State {
    #[serde(default = "default_version")]
    pub version: u32,
    #[serde(default)]
    pub comps: Vec<Comp>,
    #[serde(default)]
    pub settings: Settings,
}

fn default_version() -> u32 {
    STATE_VERSION
}

impl State {
    pub fn fresh() -> Self {
        Self {
            version: STATE_VERSION,
            comps: Vec::new(),
            settings: Settings::default(),
        }
    }

    pub fn normalize(&mut self, data: &Data) {
        self.version = STATE_VERSION;
        for comp in &mut self.comps {
            comp.name = truncate(&comp.name, 80);
            if comp.name.trim().is_empty() {
                comp.name = "Composición".to_string();
            }
            comp.notes = truncate(&comp.notes, 2000);
            if comp.id.trim().is_empty() {
                comp.id = new_id("comp");
            }
            if comp.levels.is_empty() {
                comp.levels.push(CompLevel::new(MIN_LEVEL));
            }
            for level in &mut comp.levels {
                level.level = level.level.clamp(MIN_LEVEL, MAX_LEVEL);
                let mut label: String = level
                    .level_up
                    .trim()
                    .chars()
                    .filter(|c| c.is_ascii_digit() || *c == '-')
                    .take(5)
                    .collect();
                if label.is_empty() {
                    label = default_level_up(level.level).to_string();
                }
                level.level_up = label;
                level.rerolls = level
                    .rerolls
                    .chars()
                    .filter(|c| c.is_ascii_digit() || *c == '.')
                    .take(4)
                    .collect();
                let guide = level.guide.trim().replace(['\n', '\r'], " ");
                level.guide = truncate(
                    &guide.split_whitespace().collect::<Vec<_>>().join(" "),
                    160,
                );
                level.board.resize(BOARD_SIZE, None);
                level.board.truncate(BOARD_SIZE);
                level.notes = truncate(&level.notes, 2000);
                for slot in &mut level.board {
                    let keep = match slot {
                        None => false,
                        Some(unit) => data.champion(&unit.champion_slug).is_some(),
                    };
                    if !keep {
                        *slot = None;
                        continue;
                    }
                    if let Some(unit) = slot {
                        unit.star = unit.star.clamp(1, 3);
                        // Normal items can stack (e.g. 3x Guinsoo's Rageblade);
                        // artifacts and radiant items must be unique on a unit.
                        let mut seen_unique: Vec<String> = Vec::new();
                        unit.items.retain(|slug| {
                            let Some(item) = data.item_any(slug) else {
                                return false;
                            };
                            let must_be_unique = item.category == "artifact"
                                || crate::data::is_radiant_item(slug);
                            if must_be_unique {
                                if seen_unique.iter().any(|s| s == slug) {
                                    return false;
                                }
                                seen_unique.push(slug.clone());
                            }
                            true
                        });
                        unit.items.truncate(3);
                        unit.note = truncate(&unit.note, 500);
                    }
                }
                let existing: Vec<String> = level
                    .board
                    .iter()
                    .flatten()
                    .map(|unit| unit.champion_slug.clone())
                    .collect();
                for variant in &mut level.variants {
                    variant.name = truncate(variant.name.trim(), 24);
                    if variant.name.is_empty() {
                        variant.name = "Variante".to_string();
                    }
                    let mut used: Vec<String> = Vec::new();
                    variant.swaps.retain(|swap| {
                        swap.from != swap.to
                            && existing.contains(&swap.from)
                            && data.champion(&swap.to).is_some()
                            && !used.contains(&swap.from)
                            && {
                                used.push(swap.from.clone());
                                true
                            }
                    });
                }
                level.op_condition = level.op_condition.take().filter(|cond| {
                    data.champion(&cond.champion).is_some() && data.item_any(&cond.item).is_some()
                });
            }
            comp.levels.sort_by_key(|level| level.level);
            let mut seen_levels: Vec<u8> = Vec::new();
            comp.levels.retain(|level| {
                if seen_levels.contains(&level.level) {
                    return false;
                }
                seen_levels.push(level.level);
                true
            });
        }
        self.settings.overlay_alpha = self.settings.overlay_alpha.clamp(0.25, 1.0);
        self.settings.overlay_scale = self.settings.overlay_scale.clamp(0.75, 1.5);
        self.settings.overlay_ui_version = 3;
        let valid_ids: Vec<String> = self.comps.iter().map(|comp| comp.id.clone()).collect();
        self.settings.overlay_level.retain(|id, level| {
            valid_ids.contains(id) && (MIN_LEVEL..=MAX_LEVEL).contains(level)
        });
    }

    pub fn comp_index(&self, id: &str) -> Option<usize> {
        self.comps.iter().position(|c| c.id == id)
    }

    /// Level shown by the overlay for a comp (index into `comp.levels`).
    pub fn overlay_level_index(&self, comp: &Comp) -> usize {
        let stored = self.settings.overlay_level.get(&comp.id).copied();
        stored
            .and_then(|level| comp.levels.iter().position(|entry| entry.level == level))
            .unwrap_or_else(|| comp.levels.len().saturating_sub(1))
    }

    pub fn set_overlay_level(&mut self, comp_id: &str, level: u8) {
        self.settings.overlay_level.insert(comp_id.to_string(), level);
    }
}

fn truncate(value: &str, max: usize) -> String {
    value.chars().take(max).collect()
}

/// ---------------------------------------------------------------- storage

pub fn local_dir() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Hexforge")
}

pub fn state_path() -> PathBuf {
    local_dir().join("native-state.json")
}

pub fn export_path() -> PathBuf {
    let base = std::env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    let downloads = base.join("Downloads");
    if downloads.is_dir() {
        downloads.join("hexforge-composiciones.json")
    } else {
        local_dir().join("hexforge-composiciones.json")
    }
}

pub fn load_or_seed(data: &Data) -> State {
    if let Ok(text) = fs::read_to_string(state_path()) {
        if let Ok(mut state) = serde_json::from_str::<State>(&text) {
            if state.version < STATE_VERSION {
                // Builds changed from 3 stages to level-based builds: start clean.
                state = State::fresh();
            }
            state.normalize(data);
            let _ = save(&state);
            return state;
        }
    }
    let mut state = State::fresh();
    state.normalize(data);
    let _ = save(&state);
    state
}

pub fn save(state: &State) -> io::Result<()> {
    let dir = local_dir();
    fs::create_dir_all(&dir)?;
    let text = serde_json::to_string_pretty(state).map_err(io::Error::other)?;
    let tmp = dir.join("native-state.json.tmp");
    fs::write(&tmp, text)?;
    fs::rename(tmp, state_path())?;
    Ok(())
}

pub fn export(state: &State) -> io::Result<PathBuf> {
    let path = export_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let text = serde_json::to_string_pretty(state).map_err(io::Error::other)?;
    fs::write(&path, text)?;
    Ok(path)
}

pub fn import_from_file(path: &Path) -> Result<State, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("No se pudo leer el archivo: {e}"))?;
    serde_json::from_str::<State>(&text).map_err(|e| format!("JSON no válido: {e}"))
}

pub fn import_default() -> Result<State, String> {
    let path = export_path();
    if !path.exists() {
        return Err(format!(
            "No encontré {}. Usa Exportar en la app anterior y guárdalo ahí.",
            path.display()
        ));
    }
    import_from_file(&path)
}

/// ---------------------------------------------------------------- misc

pub fn new_id(prefix: &str) -> String {
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("{prefix}_{millis:x}_{n:x}")
}

pub fn iso_now() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.000Z",
        year,
        month,
        day,
        rem / 3600,
        (rem % 3600) / 60,
        rem % 60
    )
}

fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}
