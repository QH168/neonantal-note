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

/// Thứ tự chữ ASCII theo luật xếp chữ gốc (CLDR root) mà `localeCompare` của trình duyệt dùng:
/// khoảng trắng, dấu câu, ký hiệu → chữ số → chữ cái (a A b B …). Ký tự điều khiển khác bị bỏ qua.
const THU_TU_KY_HIEU: &str = "\t\n\u{0B}\u{0C}\r _-,;:!?.'\"()[]{}@*/\\&#%`^+<=>|~$";

fn trong_so_chu(c: char) -> Option<(u32, u32)> {
    if let Some(i) = THU_TU_KY_HIEU.find(c) {
        return Some((1 + i as u32, 0));
    }
    if c.is_ascii_digit() {
        return Some((100 + (c as u32 - '0' as u32), 0));
    }
    if c.is_ascii_alphabetic() {
        let thuong = c.to_ascii_lowercase();
        return Some((200 + (thuong as u32 - 'a' as u32), if c.is_ascii_uppercase() { 1 } else { 0 }));
    }
    None // ký tự điều khiển: bỏ qua
}

/// `a.localeCompare(b)` cho chuỗi ASCII (mã dòng của app là UUID chữ thường). Có chữ ngoài ASCII thì so theo mã ký tự.
pub fn so_sanh_locale(a: &str, b: &str) -> i32 {
    use std::cmp::Ordering::*;
    let ra = |o| match o {
        Less => -1,
        Equal => 0,
        Greater => 1,
    };
    if !a.is_ascii() || !b.is_ascii() {
        return ra(a.encode_utf16().cmp(b.encode_utf16()));
    }
    let wa: Vec<(u32, u32)> = a.chars().filter_map(trong_so_chu).collect();
    let wb: Vec<(u32, u32)> = b.chars().filter_map(trong_so_chu).collect();
    let mut kq = wa.iter().map(|x| x.0).cmp(wb.iter().map(|x| x.0));
    if kq == Equal {
        kq = wa.iter().map(|x| x.1).cmp(wb.iter().map(|x| x.1));
    }
    ra(kq)
}

/// `a < b` của JavaScript cho hai chuỗi (so theo đơn vị UTF-16).
pub fn nho_hon(a: &str, b: &str) -> bool {
    a.encode_utf16().lt(b.encode_utf16())
}

/// Thay mọi đoạn khoảng trắng liên tiếp bằng một dấu cách (`replace(/\s+/g, ' ')`).
pub fn gop_trang(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut dang_trang = false;
    for c in s.chars() {
        if la_khoang_trang(c) {
            if !dang_trang {
                out.push(' ');
            }
            dang_trang = true;
        } else {
            out.push(c);
            dang_trang = false;
        }
    }
    out
}

#[cfg(test)]
mod kiem {
    use super::*;

    #[test]
    fn xep_chu_nhu_trinh_duyet() {
        assert_eq!(so_sanh_locale("a", "B"), -1);
        assert_eq!(so_sanh_locale("a", "A"), -1);
        assert_eq!(so_sanh_locale("p10", "p9"), -1);
        assert_eq!(so_sanh_locale("", "a"), -1);
        assert_eq!(so_sanh_locale("x", "x"), 0);
    }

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
