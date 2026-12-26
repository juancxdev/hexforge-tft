use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Debug, Deserialize)]
pub struct Data {
    pub traits: Vec<Trait>,
    pub champions: Vec<Champion>,
    pub items: Vec<Item>,
    /// Meta compositions bundled from guiadeparche (data/tft-set19-comps.json).
    #[serde(skip)]
    pub comps: Vec<CompTemplate>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Trait {
    pub slug: String,
    pub name: String,
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub counting_mode: Option<String>,
    #[serde(default)]
    pub bonuses: Vec<Bonus>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Bonus {
    pub needed: u32,
    pub effect: String,
    #[serde(default)]
    pub color: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Champion {
    pub slug: String,
    pub name: String,
    pub cost: u8,
    #[serde(default)]
    pub traits: Vec<String>,
    #[serde(default)]
    pub recommended: Vec<String>,
    #[serde(default)]
    pub unlock: Option<String>,
    #[serde(default)]
    pub hidden: bool,
    /// Team planner export code (3 hex digits) used by the TFT team planner.
    #[serde(default)]
    pub planner: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Item {
    pub slug: String,
    pub name: String,
    #[serde(default)]
    #[allow(dead_code)]
    pub tier: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub category: String,
    #[serde(default, rename = "buildsFrom")]
    pub builds_from: Vec<String>,
}

/// Meta composition bundled from guiadeparche (also stored as a comp's guide).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompTemplate {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub tier: String,
    #[serde(default)]
    pub difficulty: String,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub damage: String,
    #[serde(default)]
    pub tip: String,
    #[serde(default)]
    pub carry: Option<TemplateCarry>,
    #[serde(default)]
    pub item_order: Vec<String>,
    #[serde(default)]
    pub tank_item_order: Vec<String>,
    #[serde(default)]
    pub conditions: Vec<TemplateCondition>,
    #[serde(default)]
    pub augments: Vec<String>,
    #[serde(default)]
    pub best_items: HashMap<String, Vec<TemplateItemSet>>,
    #[serde(default)]
    pub best_builds: Vec<TemplateBuilds>,
    #[serde(default)]
    pub levels: Vec<TemplateLevel>,
    #[serde(default)]
    pub boards: Vec<TemplateBoard>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TemplateCarry {
    pub champion: String,
    #[serde(default)]
    pub items: Vec<String>,
    #[serde(default)]
    pub emblem: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TemplateCondition {
    #[serde(default)]
    pub item: Option<String>,
    #[serde(default)]
    pub champion: Option<String>,
    #[serde(default)]
    pub early: bool,
    #[serde(default)]
    pub op: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TemplateItemSet {
    pub champion: String,
    #[serde(default)]
    pub items: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TemplateBuilds {
    pub champion: String,
    #[serde(default)]
    pub builds: Vec<TemplateBuild>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TemplateBuild {
    #[serde(default)]
    pub items: Vec<String>,
    #[serde(default)]
    pub avg_place: f32,
    #[serde(default)]
    pub place_change: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TemplateLevel {
    #[serde(default)]
    pub level: Option<u8>,
    #[serde(default)]
    pub stage: Option<u8>,
    #[serde(default)]
    pub round: Option<u8>,
    #[serde(default)]
    pub roll: bool,
    #[serde(default)]
    pub units: Vec<TemplateUnit>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TemplateUnit {
    pub champion: String,
    #[serde(default = "default_one")]
    pub star: u8,
    #[serde(default)]
    pub items: Vec<String>,
}

fn default_one() -> u8 {
    1
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TemplateBoard {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub cells: Vec<TemplateCell>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TemplateCell {
    #[serde(default)]
    pub row: u8,
    #[serde(default)]
    pub col: u8,
    pub champion: String,
    #[serde(default = "default_one")]
    pub star: u8,
    #[serde(default)]
    pub items: Vec<String>,
}

#[derive(Deserialize)]
struct CompsFile {
    #[serde(default)]
    comps: Vec<CompTemplate>,
}

impl Data {
    pub fn get() -> &'static Data {
        static D: OnceLock<Data> = OnceLock::new();
        D.get_or_init(|| {
            let mut data: Data =
                serde_json::from_str(include_str!("../../../data/tft-set19.json"))
                    .expect("no se pudo leer data/tft-set19.json");
            let comps: CompsFile =
                serde_json::from_str(include_str!("../../../data/tft-set19-comps.json"))
                    .expect("no se pudo leer data/tft-set19-comps.json");
            data.comps = comps.comps;
            data
        })
    }

    pub fn champion(&self, slug: &str) -> Option<&Champion> {
        self.champions.iter().find(|c| c.slug == slug)
    }

    pub fn item(&self, slug: &str) -> Option<&Item> {
        self.items.iter().find(|i| i.slug == slug)
    }

    pub fn trait_by_slug(&self, slug: &str) -> Option<&Trait> {
        self.traits.iter().find(|t| t.slug == slug)
    }

    pub fn champion_by_planner(&self, code: &str) -> Option<&Champion> {
        self.champions
            .iter()
            .find(|c| c.planner.as_deref().map(|p| p.eq_ignore_ascii_case(code)).unwrap_or(false))
    }

    /// Decodes a TFT team planner code: `02` + 10 groups of 3 hex digits + `TFTSetNN`.
    pub fn decode_team_code(&self, input: &str) -> Result<Vec<&Champion>, String> {
        let cleaned: String = input
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect::<String>()
            .to_ascii_uppercase();
        if cleaned.is_empty() {
            return Err("Pega un código de equipo".to_string());
        }
        let body_end = cleaned.find("TFTSET").unwrap_or(cleaned.len());
        let body = &cleaned[..body_end];
        if body.len() < 32 {
            return Err("Código incompleto: deben ser 32 caracteres antes de TFTSet19".to_string());
        }
        if !body.starts_with("02") {
            return Err("Versión de código no soportada (se esperaba que empiece por 02)".to_string());
        }
        let hex = &body[2..32];
        if !hex.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err("El código contiene caracteres que no son hexadecimales".to_string());
        }
        let mut champs: Vec<&Champion> = Vec::new();
        let mut unknown: Vec<String> = Vec::new();
        for start in (0..30).step_by(3) {
            let chunk = &hex[start..start + 3];
            if chunk == "000" {
                continue;
            }
            match self.champion_by_planner(chunk) {
                Some(champ) => {
                    if !champs.iter().any(|c| c.slug == champ.slug) {
                        champs.push(champ);
                    }
                }
                None => unknown.push(chunk.to_string()),
            }
        }
        if !unknown.is_empty() {
            return Err(format!(
                "Códigos de campeón desconocidos: {}",
                unknown.join(", ")
            ));
        }
        if champs.is_empty() {
            return Err("El código no contiene campeones".to_string());
        }
        Ok(champs)
    }

    /// Builds the TFT team planner code for the given champions (sorted by cost and name).
    pub fn encode_team_code(&self, slugs: &[String]) -> String {
        let mut champs: Vec<&Champion> = Vec::new();
        for slug in slugs {
            if let Some(champ) = self.champion(slug) {
                if !champs.iter().any(|c| c.slug == champ.slug) {
                    champs.push(champ);
                }
            }
        }
        champs.sort_by(|a, b| {
            a.cost
                .cmp(&b.cost)
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        });
        champs.truncate(10);
        let mut code = String::from("02");
        for champ in &champs {
            code.push_str(champ.planner.as_deref().unwrap_or("000"));
        }
        for _ in champs.len()..10 {
            code.push_str("000");
        }
        code.push_str("TFTSet19");
        code
    }
}

/// Trait slug referenced by an emblem item, if any.
pub fn emblem_trait<'a>(data: &'a Data, item_slug: &str) -> Option<&'a str> {
    let base = item_slug.strip_suffix("-emblem")?;
    data.trait_by_slug(base).map(|t| t.slug.as_str())
}
