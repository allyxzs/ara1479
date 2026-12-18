//! Minimal JSON number extraction (std only, toy inputs).

pub fn get_f64(s: &str, key: &str, default: f64) -> f64 {
    let pat = format!("\"{}\"", key);
    if let Some(pos) = s.find(&pat) {
        let rest = &s[pos + pat.len()..];
        if let Some(colon) = rest.find(':') {
            let tail = rest[colon + 1..].trim_start();
            let num: String = tail.chars()
                .take_while(|c| c.is_ascii_digit() || matches!(c, '-' | '+' | '.' | 'e' | 'E'))
                .collect();
            if let Ok(v) = num.parse::<f64>() { return v; }
        }
    }
    default
}

pub fn all_f64(s: &str, key: &str) -> Vec<f64> {
    let pat = format!("\"{}\"", key);
    let mut out = Vec::new();
    let mut rest = s;
    while let Some(pos) = rest.find(&pat) {
        let tail_full = &rest[pos + pat.len()..];
        if let Some(colon) = tail_full.find(':') {
            let tail = tail_full[colon + 1..].trim_start();
            let num: String = tail.chars()
                .take_while(|c| c.is_ascii_digit() || matches!(c, '-' | '+' | '.' | 'e' | 'E'))
                .collect();
            if let Ok(v) = num.parse::<f64>() { out.push(v); }
        }
        rest = &rest[pos + pat.len()..];
    }
    out
}
