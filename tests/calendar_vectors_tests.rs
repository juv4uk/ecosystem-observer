//! Спільні проби часу й календаря з ecosystem/scripts/spilne (calendar-vectors.tsv).
//!
//! Звіряємо стовпчик «дата UTC» з `iso8601_from_unix_seconds`: для кожного рядка
//! очікуємо «YYYY-MM-DDTHH:MM:SS.000Z». Стовпчик «зсув Києва» не перевіряємо —
//! у цьому крейті немає часових поясів, лише UTC.

use ecosystem_observer::iso8601_from_unix_seconds;

const VECTORS: &str = include_str!("calendar-vectors.tsv");

#[test]
fn calendar_vectors_match_iso8601_from_unix_seconds() {
    let mut checked = 0usize;
    for (index, line) in VECTORS.lines().enumerate() {
        if line.is_empty() || line.starts_with('#') || line.starts_with("назва\t") {
            continue;
        }
        let fields: Vec<&str> = line.split('\t').collect();
        assert_eq!(
            fields.len(),
            5,
            "рядок {}: треба 5 стовпців через табуляцію, а маємо {}",
            index + 1,
            fields.len()
        );
        let name = fields[0];
        let seconds: i64 = fields[1]
            .parse()
            .unwrap_or_else(|_| panic!("рядок {} «{name}»: секунди не число", index + 1));
        let expected = format!("{}.000Z", fields[3].replace(' ', "T"));
        let got = iso8601_from_unix_seconds(seconds);
        assert_eq!(got, expected, "рядок {} «{name}»", index + 1);
        checked += 1;
    }
    assert!(checked >= 27, "перевірено лише {checked} проб");
}
