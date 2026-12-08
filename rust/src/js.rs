//! Những quy tắc nhỏ của JavaScript cần chép đúng để kết quả Rust trùng từng chữ với bản cũ.

/// Ký tự khoảng trắng theo JavaScript (`\s` trong biểu thức chính quy và `String.prototype.trim`).
pub fn la_khoang_trang(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{0B}' | '\u{0C}' | '\r' | ' ' | '\u{A0}' | '\u{1680}'
            | '\u{2000}'..='\u{200A}'
            | '\u{2028}' | '\u{2029}' | '\u{202F}' | '\u{205F}' | '\u{3000}' | '\u{FEFF}'
    )
}

/// `s.trim()` của JavaScript.
pub fn cat_trang(s: &str) -> &str {
    s.trim_matches(la_khoang_trang)
}

/// `String(n).padStart(2, '0')` cho số nguyên.
pub fn p2(n: i64) -> String {
    if n < 0 {
        // JS: String(-5).padStart(2,'0') = '-5'
        let s = n.to_string();
        if s.len() >= 2 { s } else { format!("0{s}") }
    } else {
        format!("{n:02}")
    }
}

/// Chữ số ASCII (`\d` của JavaScript, không có cờ u).
pub fn la_so(c: char) -> bool {
    c.is_ascii_digit()
}

#[cfg(test)]
mod kiem {
    use super::*;

    #[test]
    fn cat_trang_giong_js() {
        assert_eq!(cat_trang("\u{A0} 34w6d \u{FEFF}"), "34w6d");
        assert_eq!(cat_trang("\u{85}a"), "\u{85}a"); // JS không coi U+0085 là khoảng trắng
    }

    #[test]
    fn hai_chu_so() {
        assert_eq!(p2(5), "05");
        assert_eq!(p2(12), "12");
        assert_eq!(p2(2026), "2026");
    }
}
