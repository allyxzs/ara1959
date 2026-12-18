//! Minimal JSON helpers (stdlib only): field extraction + formatting.

pub fn fmt_num(v: f64) -> String {
    if v == v.trunc() && v.abs() < 1e15 {
        format!("{}", v as i64)
    } else {
        let s = format!("{:.2}", v);
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

pub fn round1(v: f64) -> f64 { (v * 10.0).round() / 10.0 }

pub fn escape(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn after_key<'a>(src: &'a str, key: &str) -> Option<&'a str> {
    let pat = format!("\"{}\"", key);
    let idx = src.find(&pat)? + pat.len();
    let rest = src[idx..].trim_start();
    rest.strip_prefix(':').map(|r| r.trim_start())
}

pub fn get_string(src: &str, key: &str) -> Option<String> {
    let rest = after_key(src, key)?.strip_prefix('"')?;
    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(out),
            '\\' => match chars.next()? {
                'n' => out.push('\n'),
                't' => out.push('\t'),
                other => out.push(other),
            },
            c => out.push(c),
        }
    }
    None
}

pub fn get_number(src: &str, key: &str) -> Option<f64> {
    let rest = after_key(src, key)?;
    let end = rest
        .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-' || c == 'e' || c == 'E' || c == '+'))
        .unwrap_or(rest.len());
    rest[..end].parse().ok()
}

/// Extract the objects of a top-level array field, e.g. "stations": [ {...}, {...} ].
pub fn get_objects(src: &str, key: &str) -> Vec<String> {
    let mut out = Vec::new();
    let rest = match after_key(src, key) { Some(r) => r, None => return out };
    let bytes: Vec<char> = rest.chars().collect();
    let mut i = 0;
    while i < bytes.len() && bytes[i] != '[' { i += 1; }
    i += 1;
    while i < bytes.len() {
        while i < bytes.len() && bytes[i] != '{' && bytes[i] != ']' { i += 1; }
        if i >= bytes.len() || bytes[i] == ']' { break; }
        let start = i;
        let mut depth = 0;
        let mut in_str = false;
        while i < bytes.len() {
            let c = bytes[i];
            if in_str {
                if c == '\\' { i += 1; } else if c == '"' { in_str = false; }
            } else if c == '"' { in_str = true; }
            else if c == '{' { depth += 1; }
            else if c == '}' { depth -= 1; if depth == 0 { i += 1; break; } }
            i += 1;
        }
        out.push(bytes[start..i].iter().collect());
    }
    out
}
