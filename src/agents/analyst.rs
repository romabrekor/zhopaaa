use crate::models::Lead;

pub fn normalize_phone(raw: &str) -> Option<String> {
    let first = raw.split([',', ';']).next().unwrap_or("");
    let mut d: String = first.chars().filter(char::is_ascii_digit).collect();
    if d.len() == 11 && d.starts_with('8') {
        d.replace_range(..1, "7");
    } else if d.len() == 10 {
        d.insert(0, '7');
    }
    (d.len() >= 11).then(|| format!("+{d}"))
}

/// Возвращает (оценка 0..100, подходит ли лид).
pub fn analyze(l: &Lead) -> (i64, bool) {
    let no_site = l.website.trim().is_empty();
    let phone = normalize_phone(&l.phone).is_some();
    let rating: f32 = l.rating.trim().replace(',', ".").parse().unwrap_or(0.0);
    let reviews: u32 = l.reviews.split_whitespace().next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let score = 50 * no_site as i64 + 20 * phone as i64
        + 15 * (rating >= 4.5) as i64 + 15 * (reviews >= 10) as i64;
    (score, no_site && phone)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phones_match() {
        assert_eq!(normalize_phone("8 (999) 000-00-00"), normalize_phone("+79990000000"));
        assert_eq!(normalize_phone(""), None);
    }
}
