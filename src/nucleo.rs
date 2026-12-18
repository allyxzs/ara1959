//! Plant protein planning: totals by food and group vs a user-set target.
use crate::json::{escape, fmt_num, get_number, get_objects, get_string, round1};
use std::collections::BTreeMap;

#[derive(Debug, Clone)]
pub struct Food {
    pub name: String,
    pub grams: f64,
    pub protein_per_100g: f64,
    pub group: String,
}

#[derive(Debug, Clone)]
pub struct Input {
    pub target_protein_g: f64,
    pub foods: Vec<Food>,
}

#[derive(Debug, Clone)]
pub struct Item {
    pub name: String,
    pub group: String,
    pub grams: f64,
    pub protein_g: f64,
    pub share_pct: f64,
}

#[derive(Debug, Clone)]
pub struct Result_ {
    pub total_protein_g: f64,
    pub foods: usize,
    pub groups: usize,
    pub target_protein_g: f64,
    pub target_pct: f64,
    pub items: Vec<Item>,
    pub by_group: Vec<(String, f64)>,
    pub notes: Vec<String>,
}

pub fn demo_input() -> Input {
    Input {
        target_protein_g: 60.0,
        foods: vec![
            Food { name: "Lentils cooked".into(), grams: 250.0, protein_per_100g: 9.0, group: "legume".into() },
            Food { name: "Tofu".into(), grams: 150.0, protein_per_100g: 8.0, group: "soy".into() },
            Food { name: "Quinoa cooked".into(), grams: 200.0, protein_per_100g: 4.4, group: "grain".into() },
            Food { name: "Peanut butter".into(), grams: 32.0, protein_per_100g: 25.0, group: "nut-seed".into() },
            Food { name: "Edamame".into(), grams: 100.0, protein_per_100g: 11.0, group: "soy".into() },
        ],
    }
}

pub fn parse_input(src: &str) -> Result<Input, String> {
    let target = get_number(src, "target_protein_g").unwrap_or(0.0);
    let objs = get_objects(src, "foods");
    if objs.is_empty() { return Err("foods must be a non-empty array".into()); }
    let mut foods = Vec::new();
    for o in &objs {
        foods.push(Food {
            name: get_string(o, "name").ok_or("food missing name")?,
            grams: get_number(o, "grams").ok_or("food missing grams")?,
            protein_per_100g: get_number(o, "protein_per_100g").ok_or("food missing protein_per_100g")?,
            group: get_string(o, "group").unwrap_or_else(|| "other".into()),
        });
    }
    Ok(Input { target_protein_g: target, foods })
}

pub fn plan(input: &Input) -> Result<Result_, String> {
    if input.foods.is_empty() { return Err("foods must be a non-empty array".into()); }
    if input.target_protein_g < 0.0 { return Err("target_protein_g cannot be negative".into()); }
    let mut raw: Vec<(String, String, f64, f64)> = Vec::new();
    let mut total = 0.0;
    let mut groups: BTreeMap<String, f64> = BTreeMap::new();
    let mut group_order: Vec<String> = Vec::new();
    for f in &input.foods {
        if f.grams <= 0.0 { return Err(format!("{} grams must be positive", f.name)); }
        if f.protein_per_100g < 0.0 || f.protein_per_100g > 100.0 {
            return Err(format!("{} protein_per_100g must be between 0 and 100", f.name));
        }
        let protein = f.grams * f.protein_per_100g / 100.0;
        total += protein;
        if !groups.contains_key(&f.group) { group_order.push(f.group.clone()); }
        *groups.entry(f.group.clone()).or_insert(0.0) += protein;
        raw.push((f.name.clone(), f.group.clone(), f.grams, protein));
    }
    let items = raw.iter().map(|(name, group, grams, protein)| Item {
        name: name.clone(), group: group.clone(), grams: *grams,
        protein_g: round1(*protein),
        share_pct: if total > 0.0 { round1(protein / total * 100.0) } else { 0.0 },
    }).collect();
    let by_group: Vec<(String, f64)> = group_order.iter()
        .map(|g| (g.clone(), round1(groups[g]))).collect();
    let mut notes = Vec::new();
    if groups.contains_key("legume") && groups.contains_key("grain") {
        notes.push("legume + grain pairing present: a classic way to broaden amino-acid coverage across the day".to_string());
    }
    if by_group.len() >= 3 {
        notes.push(format!("protein comes from {} groups: variety helps cover different nutrients", by_group.len()));
    } else {
        notes.push("protein comes from few groups: adding another group broadens coverage".to_string());
    }
    notes.push("target is your own number: this planner only does the arithmetic".to_string());
    Ok(Result_ {
        total_protein_g: round1(total),
        foods: input.foods.len(),
        groups: by_group.len(),
        target_protein_g: input.target_protein_g,
        target_pct: if input.target_protein_g > 0.0 { round1(total / input.target_protein_g * 100.0) } else { 0.0 },
        items, by_group, notes,
    })
}

pub fn result_json(r: &Result_) -> String {
    let items: Vec<String> = r.items.iter().map(|i| format!(
        "{{\"name\":\"{}\",\"group\":\"{}\",\"grams\":{},\"protein_g\":{},\"share_pct\":{}}}",
        escape(&i.name), escape(&i.group), fmt_num(i.grams), fmt_num(i.protein_g), fmt_num(i.share_pct)
    )).collect();
    let groups: Vec<String> = r.by_group.iter().map(|(g, v)| format!(
        "{{\"group\":\"{}\",\"protein_g\":{}}}", escape(g), fmt_num(*v)
    )).collect();
    let notes: Vec<String> = r.notes.iter().map(|n| format!("\"{}\"", escape(n))).collect();
    format!(
        "{{\n  \"total_protein_g\": {},\n  \"foods\": {},\n  \"groups\": {},\n  \"target_protein_g\": {},\n  \"target_pct\": {},\n  \"items\": [{}],\n  \"by_group\": [{}],\n  \"notes\": [{}]\n}}",
        fmt_num(r.total_protein_g), r.foods, r.groups, fmt_num(r.target_protein_g),
        fmt_num(r.target_pct), items.join(", "), groups.join(", "), notes.join(", ")
    )
}

pub fn run_json(src: &str) -> Result<String, String> {
    Ok(result_json(&plan(&parse_input(src)?)?))
}

pub fn demo_result() -> Result<String, String> {
    Ok(result_json(&plan(&demo_input())?))
}

pub fn demo_bars() -> Vec<(String, f64, String)> {
    plan(&demo_input()).unwrap().items.iter()
        .map(|i| (i.name.clone(), i.protein_g, "g".to_string())).collect()
}
