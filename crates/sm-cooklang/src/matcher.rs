use std::collections::HashSet;

use serde::{Deserialize, Serialize};

/// Kompaktes Warenkunde-Profil (z. B. aus TaxoLang `<projekt>/taxo/`), unabhängig von `sm-core`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WarenkundeEntry {
    pub id: String,
    pub title: String,
    pub category: String,
    #[serde(default)]
    pub synonyms: Vec<String>,
    #[serde(default)]
    pub saison: String,
    #[serde(default)]
    pub lagerung: String,
    #[serde(default)]
    pub ersatz: String,
}

/// Treffer beim Abgleich einer Rezeptzutat gegen den Warenkunde-Bestand.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IngredientWarenkundeMatch {
    pub ingredient: String,
    pub card_id: String,
    pub title: String,
    pub category: String,
    pub saison: String,
    pub lagerung: String,
    pub ersatz: String,
}

fn normalize_term(raw: &str) -> String {
    raw.trim()
        .to_lowercase()
        .replace('ß', "ss")
        .replace(['-', '_'], " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn term_variants(term: &str) -> Vec<String> {
    let base = normalize_term(term);
    if base.is_empty() {
        return Vec::new();
    }
    let mut out = vec![base.clone()];
    if base.chars().count() >= 4 {
        for suffix in ["en", "er", "es", "n", "e", "s"] {
            if let Some(stem) = base.strip_suffix(suffix) {
                if stem.chars().count() >= 3 {
                    out.push(stem.to_string());
                }
            }
        }
    }
    out
}

fn terms_match(ingredient_variants: &[String], entry_term: &str) -> bool {
    let entry_variants = term_variants(entry_term);
    if entry_variants.is_empty() {
        return false;
    }
    // Exakte oder einfache Plural-Übereinstimmung (bei Mindestlänge)
    for iv in ingredient_variants {
        for ev in &entry_variants {
            if iv == ev {
                return true;
            }
        }
    }
    false
}

/// Gleicht Rezeptzutaten gegen Titel und `~`-Synonyme einer Warenkunde-Liste ab.
pub fn match_ingredients_to_warenkunde(
    ingredient_names: &[String],
    entries: &[WarenkundeEntry],
) -> Vec<IngredientWarenkundeMatch> {
    if ingredient_names.is_empty() || entries.is_empty() {
        return Vec::new();
    }

    let mut out = Vec::new();
    let mut seen: HashSet<(String, String)> = HashSet::new();

    for ing in ingredient_names {
        let ing_vars = term_variants(ing);
        if ing_vars.is_empty() {
            continue;
        }
        let ing_key = normalize_term(ing);

        for entry in entries {
            let pair = (ing_key.clone(), entry.id.clone());
            if seen.contains(&pair) {
                continue;
            }
            let matched = terms_match(&ing_vars, &entry.title)
                || entry.synonyms.iter().any(|syn| terms_match(&ing_vars, syn));
            if matched {
                seen.insert(pair);
                out.push(IngredientWarenkundeMatch {
                    ingredient: ing.clone(),
                    card_id: entry.id.clone(),
                    title: entry.title.clone(),
                    category: entry.category.clone(),
                    saison: entry.saison.clone(),
                    lagerung: entry.lagerung.clone(),
                    ersatz: entry.ersatz.clone(),
                });
            }
        }
    }

    out
}
