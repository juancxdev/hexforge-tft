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

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Stage {
    #[serde(default = "empty_board")]
    pub board: Vec<Option<Unit>>,
    #[serde(default)]
    pub notes: String,
    /// True when the player cleared this stage on purpose: an empty stage
    /// is then left empty instead of inheriting the previous stage's board.
    #[serde(default)]
    pub detached: bool,
    /// Target level for this phase (e.g. 8 for "Nv 8").
    #[serde(default)]
    pub level: Option<u8>,
    /// Target round label for this phase (e.g. "3-5").
    #[serde(default)]
    pub round: Option<String>,
}

impl Default for Stage {
    fn default() -> Self {
        Self {
            board: empty_board(),
            notes: String::new(),
            detached: false,
            level: None,
            round: None,
        }
    }
}

pub fn empty_board() -> Vec<Option<Unit>> {
    vec![None; BOARD_SIZE]
}

impl Stage {
    pub fn filled(&self) -> usize {
        self.board.iter().filter(|u| u.is_some()).count()
    }

    pub fn first_empty(&self) -> Option<usize> {
        self.board.iter().position(|u| u.is_none())
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Stages {
    #[serde(default)]
    pub early: Stage,
    #[serde(default)]
    pub mid: Stage,
    #[serde(default)]
    pub late: Stage,
}

impl Stages {
    pub fn get(&self, id: StageId) -> &Stage {
        match id {
            StageId::Early => &self.early,
            StageId::Mid => &self.mid,
            StageId::Late => &self.late,
        }
    }

    pub fn get_mut(&mut self, id: StageId) -> &mut Stage {
        match id {
            StageId::Early => &mut self.early,
            StageId::Mid => &mut self.mid,
            StageId::Late => &mut self.late,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StageId {
    Early,
    Mid,
    Late,
}

impl StageId {
    pub fn as_str(self) -> &'static str {
        match self {
            StageId::Early => "early",
            StageId::Mid => "mid",
            StageId::Late => "late",
        }
    }

    pub fn from_str(value: &str) -> Self {
        match value {
            "mid" => StageId::Mid,
            "late" => StageId::Late,
            _ => StageId::Early,
        }
    }

    pub fn all() -> [StageId; 3] {
        [StageId::Early, StageId::Mid, StageId::Late]
    }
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
    #[serde(default)]
    pub stages: Stages,
    /// Meta guide when the comp was created from a template.
    #[serde(default)]
    pub guide: Option<crate::data::CompTemplate>,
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
            stages: Stages::default(),
            guide: None,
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
    pub overlay_stage: HashMap<String, String>,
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

impl Default for Settings {
    fn default() -> Self {
        Self {
            overlay_alpha: default_alpha(),
            overlay_scale: default_scale(),
            overlay_ui_version: default_overlay_version(),
            overlay_stage: HashMap::new(),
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
    #[serde(default = "default_true")]
    pub seeded: bool,
    #[serde(default)]
    pub settings: Settings,
}

fn default_version() -> u32 {
    1
}
fn default_true() -> bool {
    true
}

impl State {
    pub fn fresh(with_sample: bool) -> Self {
        Self {
            version: 1,
            comps: if with_sample {
                let pentakill = sample_comp();
                let mut test = sample_comp();
                test.name = "Test · Ejemplo".to_string();
                vec![pentakill, test]
            } else {
                Vec::new()
            },
            seeded: true,
            settings: Settings::default(),
        }
    }

    pub fn normalize(&mut self, data: &Data) {
        self.version = 1;
        for comp in &mut self.comps {
            comp.name = truncate(&comp.name, 80);
            if comp.name.trim().is_empty() {
                comp.name = "Composición".to_string();
            }
            comp.notes = truncate(&comp.notes, 2000);
            if comp.id.trim().is_empty() {
                comp.id = new_id("comp");
            }
            for stage_id in StageId::all() {
                let stage = comp.stages.get_mut(stage_id);
                stage.board.resize(BOARD_SIZE, None);
                stage.board.truncate(BOARD_SIZE);
                stage.notes = truncate(&stage.notes, 2000);
                for slot in &mut stage.board {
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
                        let mut seen: Vec<String> = Vec::new();
                        unit.items.retain(|slug| {
                            if data.item(slug).is_none() || seen.iter().any(|s| s == slug) {
                                return false;
                            }
                            seen.push(slug.clone());
                            true
                        });
                        unit.items.truncate(3);
                        unit.note = truncate(&unit.note, 500);
                    }
                }
            }
        }
        self.settings.overlay_alpha = self.settings.overlay_alpha.clamp(0.25, 1.0);
        self.settings.overlay_scale = self.settings.overlay_scale.clamp(0.75, 1.5);
        self.settings.overlay_ui_version = 2;
        self.settings.overlay_stage.retain(|id, stage| {
            id.len() <= 80 && matches!(stage.as_str(), "early" | "mid" | "late")
        });
    }

    pub fn comp_index(&self, id: &str) -> Option<usize> {
        self.comps.iter().position(|c| c.id == id)
    }

    pub fn overlay_stage(&self, comp_id: &str) -> StageId {
        self.settings
            .overlay_stage
            .get(comp_id)
            .map(|s| StageId::from_str(s))
            .unwrap_or(StageId::Late)
    }

    pub fn set_overlay_stage(&mut self, comp_id: &str, stage: StageId) {
        self.settings
            .overlay_stage
            .insert(comp_id.to_string(), stage.as_str().to_string());
    }
}

fn truncate(value: &str, max: usize) -> String {
    value.chars().take(max).collect()
}

/// ---------------------------------------------------------------- sample

fn sample_comp() -> Comp {
    let mut comp = Comp::new("Pentakill · Ejemplo");
    comp.is_example = true;
    comp.notes =
        "Composición de ejemplo para que veas cómo funciona Hexforge. Edita, borra o crea la tuya."
            .to_string();

    let early = &mut comp.stages.early;
    early.board[24] = Some(Unit::new("gnar", 1, &["guinsoos-rageblade"]));
    early.board[16] = Some(Unit::new("olaf", 1, &["gargoyle-stoneplate"]));
    early.board[26] = Some(Unit::new("karthus", 1, &["blue-buff2"]));
    early.board[22] = Some(Unit::new("viego", 1, &["hand-of-justice"]));
    early.notes = "Sube nivel 4 y juega la copia más fuerte. No gastes oro en refills.".to_string();

    let mid = &mut comp.stages.mid;
    mid.board[15] = Some(Unit::new(
        "olaf",
        2,
        &["gargoyle-stoneplate", "spiritvisage"],
    ));
    mid.board[17] = Some(Unit::new("yorick", 2, &["sunfire-cape"]));
    mid.board[22] = Some(Unit::new("viego", 2, &["hand-of-justice"]));
    mid.board[24] = Some(Unit::new(
        "gnar",
        2,
        &["guinsoos-rageblade", "giant-slayer"],
    ));
    mid.board[26] = Some(Unit::new("karthus", 2, &["blue-buff2", "jeweled-gauntlet"]));
    mid.notes = "Nivel 7: rueda por Olaf y Yorick. Guarda oro para subir a 8.".to_string();

    let late = &mut comp.stages.late;
    late.board[15] = Some(Unit::new(
        "olaf",
        2,
        &["gargoyle-stoneplate", "spiritvisage", "sunfire-cape"],
    ));
    late.board[17] = Some(Unit::new(
        "yorick",
        2,
        &["gargoyle-stoneplate", "spiritvisage", "sunfire-cape"],
    ));
    late.board[19] = Some(Unit::new(
        "mordekaiser",
        2,
        &["guinsoos-rageblade", "bloodthirster", "titans-resolve"],
    ));
    late.board[22] = Some(Unit::new("viego", 2, &[]));
    late.board[23] = Some(Unit::new("kayle", 2, &[]));
    late.board[24] = Some(Unit::new("gnar", 2, &[]));
    late.board[26] = Some(Unit::new("karthus", 2, &[]));
    late.notes =
        "Pentakill 7 activo. Mantén a Mordekaiser delante y a Kayle/Gnar protegidos.".to_string();

    comp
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
            state.normalize(data);
            return state;
        }
    }
    if let Some(mut state) = import_from_webview2() {
        state.normalize(data);
        return state;
    }
    let mut state = State::fresh(true);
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

/// Best effort: recover the JSON stored in the Tauri/WebView2 localStorage.
fn import_from_webview2() -> Option<State> {
    let dir = std::env::var_os("LOCALAPPDATA").map(PathBuf::from)?;
    let leveldb = dir
        .join("com.hexforge.tft")
        .join("EBWebView")
        .join("Default")
        .join("Local Storage")
        .join("leveldb");
    if !leveldb.is_dir() {
        return None;
    }
    let mut files: Vec<PathBuf> = fs::read_dir(&leveldb)
        .ok()?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| {
            p.extension()
                .and_then(|x| x.to_str())
                .map(|x| x == "log" || x == "ldb")
                .unwrap_or(false)
        })
        .collect();
    files.sort();
    files.reverse();
    for file in files {
        let Ok(bytes) = fs::read(&file) else {
            continue;
        };
        if let Some(json) = extract_json(&bytes) {
            if let Ok(mut state) = serde_json::from_str::<State>(&json) {
                if state.comps.iter().any(|c| !c.stages.late.board.is_empty()) {
                    state.normalize(Data::get());
                    return Some(state);
                }
            }
        }
    }
    None
}

fn extract_json(bytes: &[u8]) -> Option<String> {
    let marker = b"\"comps\":[";
    let pos = bytes
        .windows(marker.len())
        .position(|window| window == marker)?;
    let start = bytes[..pos].iter().rposition(|&b| b == b'{')?;
    let mut depth = 0i32;
    let mut in_string = false;
    let mut escaped = false;
    for (offset, &b) in bytes[start..].iter().enumerate() {
        if in_string {
            if escaped {
                escaped = false;
            } else if b == b'\\' {
                escaped = true;
            } else if b == b'"' {
                in_string = false;
            }
            continue;
        }
        match b {
            b'"' => in_string = true,
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return String::from_utf8(bytes[start..start + offset + 1].to_vec()).ok();
                }
            }
            _ => {}
        }
    }
    None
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
