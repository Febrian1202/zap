use crate::core::env::replace_variables;
use serde::de::IgnoredAny;

// Angka ini tetap JSON yang valid di dalam teks, sebagai nilai, dan menempel pada angka lain.
const PLACEHOLDER: &str = "1";

/// Nilai Content-Type ini berarti JSON, termasuk turunannya seperti `application/problem+json`.
pub fn is_json_type(content_type: &str) -> bool {
    let media_type = content_type.split(';').next().unwrap_or_default();
    let Some((_, subtype)) = media_type.trim().split_once('/') else {
        return false;
    };
    let subtype = subtype.to_ascii_lowercase();
    subtype == "json" || subtype.ends_with("+json")
}

/// Nomor baris kesalahan JSON pertama, mulai dari 1. `None` kalau tidak ada kesalahan.
///
/// `{{variabel}}` boleh ada di mana saja. Kesalahan yang disebabkan olehnya diabaikan,
/// karena nilainya belum diketahui.
pub fn json_error_line(text: &str) -> Option<usize> {
    let mut variables = Vec::new();
    let text = replace_variables(text, |_, position| {
        variables.push(position);
        Ok(PLACEHOLDER)
    })
    .ok()?;

    let error = serde_json::from_str::<IgnoredAny>(&text).err()?;
    let line_start: usize = text
        .split_inclusive('\n')
        .take(error.line().saturating_sub(1))
        .map(str::len)
        .sum();
    // Kolom 0 berarti karakter baris baru di akhir baris sebelumnya.
    let position = (line_start + error.column()).saturating_sub(1);
    let before = text.as_bytes().get(..position).unwrap_or_default();
    // Di dalam teks, variabel tidak pernah salah. Yang salah pasti teksnya sendiri.
    if variables.contains(&position) && !ends_inside_string(before) {
        return None;
    }

    Some(before.iter().filter(|byte| **byte == b'\n').count() + 1)
}

fn ends_inside_string(json: &[u8]) -> bool {
    let mut inside = false;
    let mut escaped = false;
    for byte in json {
        match byte {
            _ if escaped => escaped = false,
            b'\\' => escaped = inside,
            b'"' => inside = !inside,
            _ => {}
        }
    }
    inside
}

// Unit test untuk json.rs
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_types_are_recognized() {
        for content_type in [
            "application/json",
            "Application/JSON; charset=utf-8",
            " text/json ",
            "application/vnd.api+json",
        ] {
            assert!(is_json_type(content_type), "{content_type}");
        }
        for content_type in ["", "text/plain", "application/jsonp", "{{tipe}}", "json"] {
            assert!(!is_json_type(content_type), "{content_type}");
        }
    }

    #[test]
    fn valid_json_has_no_error() {
        for text in [
            "{}",
            "[1, 2.5e3, null]\n",
            "{\r\n  \"a\": {\"b\": {}}\r\n}",
            "\"teks\"",
        ] {
            assert_eq!(json_error_line(text), None, "{text}");
        }
    }

    #[test]
    fn error_points_at_the_line_that_is_wrong() {
        for (text, line) in [
            ("bukan json", 1),
            ("{\n  \"a\": 1,\n}", 3),
            ("{\n  \"a\": salah\n}", 2),
            // Kutip penutup yang lupa ditulis baru ketahuan di ujung barisnya.
            ("{\n  \"a\": \"x\n}", 2),
            ("{\r\n  \"a\": \"x\r\n}", 2),
            ("{\n  \"é\": 1\n  \"b\": 2\n}", 3),
            ("{}\n{}", 2),
            ("{\n  \"a\": 1", 2),
        ] {
            assert_eq!(json_error_line(text), Some(line), "{text}");
        }
    }

    #[test]
    fn variables_are_not_errors() {
        for text in [
            r#"{"a": "{{x}}", "b": {{x}}, "c": [{{x}}, -{{x}}, 1{{x}}]}"#,
            r#"{"a":{"b":{{x}}}}"#,
            "{{x}}",
            "{{x}}{{y}}",
            // Nama field dan beberapa field sekaligus juga boleh dari variabel.
            r#"{ {{x}}: 1 }"#,
            r#"{ {{x}} }"#,
            r#"{"a": 1 {{x}}}"#,
        ] {
            assert_eq!(json_error_line(text), None, "{text}");
        }
    }

    #[test]
    fn errors_next_to_variables_are_still_found() {
        for (text, line) in [
            ("{\n  \"a\": {{x}}\n  \"b\": 2\n}", 3),
            ("{\n  \"a\": \"{{x}}\n}", 2),
            ("{\n  \"a\": \"\\\"{{x}}\n}", 2),
            ("{\n  \"a\": {{x}},\n}", 3),
        ] {
            assert_eq!(json_error_line(text), Some(line), "{text}");
        }
    }
}
