use cooklang::quantity::{Number, Value};

/// Normalisiert gängige deutsche und englische Kücheneinheiten in kompakte Druckformen.
pub fn normalize_unit(unit: &str) -> String {
    let trimmed = unit.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    match trimmed.to_ascii_lowercase().as_str() {
        "g" | "gr" | "gram" | "grams" | "gramm" => "g".to_string(),
        "kg" | "kilo" | "kilogram" | "kilograms" | "kilogramm" => "kg".to_string(),
        "mg" | "milligram" | "milligrams" | "milligramm" => "mg".to_string(),
        "ml" | "milliliter" | "milliliters" | "millilitre" | "millilitres" => "ml".to_string(),
        "cl" | "zentiliter" => "cl".to_string(),
        "dl" | "deziliter" => "dl".to_string(),
        "l" | "liter" | "liters" | "litre" | "litres" => "l".to_string(),
        "tl" | "tsp" | "teaspoon" | "teaspoons" => "TL".to_string(),
        "el" | "tbsp" | "tablespoon" | "tablespoons" => "EL".to_string(),
        "prise" | "prisen" | "pinch" | "pinches" => "Prise".to_string(),
        "stk" | "stk." | "stück" | "stueck" | "pc" | "pcs" | "piece" | "pieces" => {
            "Stk.".to_string()
        }
        "min" | "min." | "minute" | "minutes" | "minuten" => "Min.".to_string(),
        "h" | "hr" | "hrs" | "hour" | "hours" | "std" | "std." | "stunde" | "stunden" => {
            "Std.".to_string()
        }
        "s" | "sec" | "secs" | "sek" | "sek." | "second" | "seconds" | "sekunde" | "sekunden" => {
            "Sek.".to_string()
        }
        _ => match trimmed {
            "Teelöffel" | "teelöffel" => "TL".to_string(),
            "Esslöffel" | "esslöffel" => "EL".to_string(),
            "Stück" | "stück" => "Stk.".to_string(),
            _ => trimmed.to_string(),
        },
    }
}

fn fraction_glyph(num: u32, den: u32) -> Option<&'static str> {
    match (num, den) {
        (1, 2) => Some("½"),
        (1, 3) => Some("⅓"),
        (2, 3) => Some("⅔"),
        (1, 4) => Some("¼"),
        (3, 4) => Some("¾"),
        (1, 5) => Some("⅕"),
        (2, 5) => Some("⅖"),
        (3, 5) => Some("⅗"),
        (4, 5) => Some("⅘"),
        (1, 6) => Some("⅙"),
        (5, 6) => Some("⅚"),
        (1, 8) => Some("⅛"),
        (3, 8) => Some("⅜"),
        (5, 8) => Some("⅝"),
        (7, 8) => Some("⅞"),
        _ => None,
    }
}

fn format_float_de(val: f64) -> String {
    if !val.is_finite() {
        return String::new();
    }
    let abs = val.abs();
    if abs < 1e-6 {
        return "0".to_string();
    }

    // Für typische Küchenmengen (< 10) nahe Viertel-/Drittelbrüchen sauber runden
    if val > 0.0 && val < 10.0 {
        let whole = val.floor() as u32;
        let frac = val - (whole as f64);
        let candidates: &[(f64, &str)] = &[
            (0.0, ""),
            (0.25, "¼"),
            (1.0 / 3.0, "⅓"),
            (0.5, "½"),
            (2.0 / 3.0, "⅔"),
            (0.75, "¾"),
            (1.0, ""),
        ];
        for &(target, glyph) in candidates {
            if (frac - target).abs() < 0.02 {
                if target == 1.0 {
                    return (whole + 1).to_string();
                }
                if glyph.is_empty() {
                    return whole.to_string();
                }
                if whole == 0 {
                    return glyph.to_string();
                }
                return format!("{whole} {glyph}");
            }
        }
    }

    // Größere Mengen (>= 100) ganzzahlig; sonst maximal 2 Dezimalstellen ohne Nachnullen
    let rounded = if abs >= 100.0 {
        val.round()
    } else if abs >= 10.0 {
        (val * 10.0).round() / 10.0
    } else {
        (val * 100.0).round() / 100.0
    };

    if (rounded - rounded.round()).abs() < 1e-6 {
        return format!("{:.0}", rounded.round());
    }
    let s = if abs >= 10.0 {
        format!("{rounded:.1}")
    } else {
        format!("{rounded:.2}")
    };
    let trimmed = s.trim_end_matches('0').trim_end_matches('.');
    trimmed.replace('.', ",")
}

/// Formatiert eine `cooklang::quantity::Number` druckreif auf Deutsch (inkl. Bruchglyphen).
pub fn format_number_de(num: Number) -> String {
    match num {
        Number::Regular(v) => format_float_de(v),
        Number::Fraction {
            whole,
            num,
            den,
            err,
        } => {
            if den == 0 || err.abs() > 0.02 {
                return format_float_de(num_value_fallback(whole, num, den, err));
            }
            if num == 0 {
                return whole.to_string();
            }
            let frac_str = if let Some(g) = fraction_glyph(num, den) {
                g.to_string()
            } else {
                format!("{num}/{den}")
            };
            if whole == 0 {
                frac_str
            } else {
                format!("{whole} {frac_str}")
            }
        }
    }
}

fn num_value_fallback(whole: u32, num: u32, den: u32, err: f64) -> f64 {
    if den == 0 {
        whole as f64 + err
    } else {
        whole as f64 + err + (num as f64 / den as f64)
    }
}

/// Formatiert einen `Value` samt optionaler Einheit druckreif auf Deutsch.
pub fn format_quantity_de(val: &Value, unit: Option<&str>) -> String {
    let num_str = match val {
        Value::Number(n) => format_number_de(*n),
        Value::Range { start, end } => {
            format!("{}–{}", format_number_de(*start), format_number_de(*end))
        }
        Value::Text(t) => t.trim().to_string(),
    };
    let norm_unit = unit.map(normalize_unit).unwrap_or_default();
    if num_str.is_empty() {
        norm_unit
    } else if norm_unit.is_empty() {
        num_str
    } else {
        format!("{num_str}\u{00a0}{norm_unit}")
    }
}
