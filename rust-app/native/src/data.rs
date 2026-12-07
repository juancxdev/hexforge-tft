use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Debug, Deserialize)]
pub struct Data {
    pub traits: Vec<Trait>,
    pub champions: Vec<Champion>,
    pub items: Vec<Item>,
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

impl Data {
    pub fn get() -> &'static Data {
        static D: OnceLock<Data> = OnceLock::new();
        D.get_or_init(|| {
            serde_json::from_str(include_str!("../../../data/tft-set19.json"))
                .expect("no se pudo leer data/tft-set19.json")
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
}

/// Trait slug referenced by an emblem item, if any.
pub fn emblem_trait<'a>(data: &'a Data, item_slug: &str) -> Option<&'a str> {
    let base = item_slug.strip_suffix("-emblem")?;
    data.trait_by_slug(base).map(|t| t.slug.as_str())
}
