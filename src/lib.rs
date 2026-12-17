
pub mod web;

#[derive(Debug, Clone, PartialEq)]
pub struct Risk { pub id: &'static str, pub score: i64, pub level: &'static str }

pub fn level(score: i64) -> &'static str {
    if score <= 3 { "green" } else if score <= 6 { "yellow" } else { "red" }
}

/// Extract a numeric field from flat JSON like {"smoke":7,...} (stdlib only).
pub fn num_field(json: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = json.find(&pat)? + pat.len();
    let rest = json[i..].trim_start().strip_prefix(':')?.trim_start();
    let end = rest.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-')).unwrap_or(rest.len());
    rest[..end].parse().ok()
}
pub fn bool_field(json: &str, key: &str) -> bool {
    let pat = format!("\"{}\"", key);
    if let Some(i) = json.find(&pat) {
        let rest = json[i + pat.len()..].trim_start();
        if let Some(r) = rest.strip_prefix(':') { return r.trim_start().starts_with("true"); }
    }
    false
}

pub fn guardian(smoke: i64, dust: i64, ozone: i64, traffic: i64, sensitive: bool) -> Result<String, String> {
    let raw = [("smoke", smoke), ("dust", dust), ("ozone", ozone), ("traffic", traffic)];
    for (id, s) in raw { if !(0..=10).contains(&s) { return Err(format!("{} must be 0..10", id)); } }
    let risks: Vec<Risk> = raw.iter().map(|(id, s)| Risk { id, score: *s, level: level(*s) }).collect();
    let weights = [3, 2, 2, 3];
    let mut overall: i64 = raw.iter().zip(weights).map(|((_, s), w)| s * w).sum::<i64>() / 10;
    if sensitive && overall < 10 { overall += 1; }
    let mut prevention: Vec<&str> = vec!["check_official"];
    if smoke >= 4 || traffic >= 4 { prevention.push("close_windows"); }
    if smoke >= 4 || dust >= 4 { prevention.push("run_filter"); }
    if overall >= 7 { prevention.push("mask_out"); }
    if traffic >= 4 { prevention.push("avoid_traffic"); }
    if ozone >= 4 { prevention.push("hydrate"); }
    let risks_json: Vec<String> = risks.iter().map(|r| format!("{{\"id\":\"{}\",\"score\":{},\"level\":\"{}\"}}", r.id, r.score, r.level)).collect();
    let prev_json: Vec<String> = prevention.iter().map(|p| format!("\"{}\"", p)).collect();
    Ok(format!("{{\"date\":\"2026-12-17\",\"risks\":[{}],\"overall_score\":{},\"overall_level\":\"{}\",\"sensitive\":{},\"prevention\":[{}]}}",
        risks_json.join(","), overall, level(overall), sensitive, prev_json.join(",")))
}

pub fn guardian_json(input: &str) -> Result<String, String> {
    let get = |k: &str| num_field(input, k).map(|v| v.round() as i64).ok_or_else(|| format!("missing {}", k));
    guardian(get("smoke")?, get("dust")?, get("ozone")?, get("traffic")?, bool_field(input, "sensitive"))
}

pub fn demo_json() -> String { guardian(7, 4, 6, 8, true).unwrap() }

pub fn grafico_svg() -> String {
    let raw = [("Smoke", 7), ("Dust", 4), ("Ozone", 6), ("Traffic", 8)];
    let mut s = String::from("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 800 420\" font-family=\"sans-serif\">\n<rect width=\"800\" height=\"420\" fill=\"#070b14\"/><text x=\"40\" y=\"48\" font-size=\"26\" font-weight=\"bold\" fill=\"#e8eef7\">ARA 1023 — air risk shield</text>\n");
    for (i, (name, score)) in raw.iter().enumerate() {
        let y = 90 + i * 76;
        s.push_str(&format!("<text x=\"40\" y=\"{}\" font-size=\"17\" fill=\"#a9b7c9\">{}</text><rect x=\"40\" y=\"{}\" width=\"560\" height=\"22\" rx=\"11\" fill=\"#ffffff22\"/><rect x=\"40\" y=\"{}\" width=\"{}\" height=\"22\" rx=\"11\" fill=\"#fbbf24\"/><text x=\"620\" y=\"{}\" font-size=\"22\" font-weight=\"bold\" fill=\"#fbbf24\">{}/10</text>\n",
            y, name, y + 10, y + 10, score * 56, y + 28, score));
    }
    s.push_str("</svg>\n");
    s
}
