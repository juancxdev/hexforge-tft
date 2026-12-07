use crate::data::{Bonus, Data, Trait};
use crate::model::Unit;
use std::collections::{HashMap, HashSet};

pub struct SynRow<'a> {
    pub tr: &'a Trait,
    pub count: u32,
    pub active: bool,
    pub active_bonus: Option<&'a Bonus>,
    pub next: Option<&'a Bonus>,
    pub active_needed: u32,
    pub breakpoints: Vec<u32>,
}

pub fn compute<'a>(data: &'a Data, board: &[Option<Unit>]) -> Vec<SynRow<'a>> {
    let mut counts: HashMap<&'a str, u32> = HashMap::new();
    let mut seen: HashSet<&str> = HashSet::new();

    for unit in board.iter().flatten() {
        let Some(champ) = data.champion(&unit.champion_slug) else {
            continue;
        };
        if !seen.insert(champ.slug.as_str()) {
            continue;
        }
        for trait_slug in &champ.traits {
            let Some(tr) = data.trait_by_slug(trait_slug) else {
                continue;
            };
            let amount = if tr.counting_mode.as_deref() == Some("starLevel") {
                unit.star.max(1) as u32
            } else {
                1
            };
            *counts.entry(tr.slug.as_str()).or_insert(0) += amount;
        }
        for item in &unit.items {
            if let Some(slug) = crate::data::emblem_trait(data, item) {
                *counts.entry(slug).or_insert(0) += 1;
            }
        }
    }

    let mut rows = Vec::with_capacity(counts.len());
    for (slug, count) in counts {
        let Some(tr) = data.trait_by_slug(slug) else {
            continue;
        };
        let mut bonuses: Vec<&Bonus> = tr.bonuses.iter().collect();
        bonuses.sort_by_key(|b| b.needed);
        let first = bonuses.first().map(|b| b.needed).unwrap_or(1);
        let reached: Vec<&Bonus> = bonuses
            .iter()
            .copied()
            .filter(|b| b.needed <= count)
            .collect();
        let active_needed = reached.iter().map(|b| b.needed).max().unwrap_or(0);
        let active_bonus = reached.iter().copied().find(|b| b.needed == active_needed);
        let next = bonuses.iter().copied().find(|b| b.needed > count);
        let mut breakpoints = Vec::new();
        for bonus in &bonuses {
            if !breakpoints.contains(&bonus.needed) {
                breakpoints.push(bonus.needed);
            }
        }
        rows.push(SynRow {
            tr,
            count,
            active: count >= first,
            active_bonus,
            next,
            active_needed,
            breakpoints,
        });
    }

    rows.sort_by(|a, b| {
        b.active
            .cmp(&a.active)
            .then(b.count.cmp(&a.count))
            .then_with(|| kind_rank(&a.tr.kind).cmp(&kind_rank(&b.tr.kind)))
            .then_with(|| a.tr.name.cmp(&b.tr.name))
    });
    rows
}

fn kind_rank(kind: &str) -> u8 {
    if kind == "origin" {
        0
    } else {
        1
    }
}

pub fn row_tier(row: &SynRow<'_>) -> &'static str {
    if !row.active {
        return "inactive";
    }
    match row
        .active_bonus
        .map(|b| b.color.as_str())
        .unwrap_or("bronze")
    {
        "silver" => "silver",
        "gold" => "gold",
        "platinum" => "platinum",
        "legendary" => "legendary",
        _ => "bronze",
    }
}
