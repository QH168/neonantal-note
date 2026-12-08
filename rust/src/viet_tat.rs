//! Luật thay chữ viết tắt (bản Rust của src/lib/viet-tat.js).
//! Vị trí con trỏ (caret, batDau) đếm theo đơn vị UTF-16 như JavaScript, nên mọi phép cắt chữ làm trên mảng u16.

use crate::js::la_khoang_trang;
use serde::Serialize;

pub fn u16_cua(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

pub fn chu_cua(v: &[u16]) -> String {
    String::from_utf16_lossy(v)
}

fn trang16(u: u16) -> bool {
    char::from_u32(u as u32).is_some_and(la_khoang_trang)
}

/// Vị trí theo cách `String.prototype.slice` hiểu một số (âm thì đếm từ cuối, NaN là 0, vượt thì kẹp).
pub fn vi_tri_cat(len: usize, x: f64) -> usize {
    if x.is_nan() {
        return 0;
    }
    let x = x.trunc();
    if x < 0.0 {
        (len as f64 + x).max(0.0) as usize
    } else {
        x.min(len as f64) as usize
    }
}

/// `s.slice(a, b)` của JavaScript.
pub fn cat(v: &[u16], a: f64, b: Option<f64>) -> &[u16] {
    let dau = vi_tri_cat(v.len(), a);
    let cuoi = b.map_or(v.len(), |b| vi_tri_cat(v.len(), b));
    if dau >= cuoi { &[] } else { &v[dau..cuoi] }
}

/// `chuanKey`: '/KMDM ' → 'kmdm' (bỏ '/' đầu sau khoảng trắng, bỏ mọi khoảng trắng, chữ thường).
pub fn chuan_key(s: &str) -> String {
    let dau_trang = s.trim_start_matches(la_khoang_trang);
    let bo_gach = dau_trang.strip_prefix('/').unwrap_or(s);
    let s = if dau_trang.starts_with('/') { bo_gach } else { s };
    s.chars().filter(|c| !la_khoang_trang(*c)).collect::<String>().to_lowercase()
}

/// `taoMap`: danh sách (key, nội dung nếu là chuỗi) → các cặp (key chuẩn, nội dung) theo thứ tự gặp đầu tiên, nội dung sau cùng thắng.
pub fn tao_map(key: &[String], noi_dung: &[Option<String>]) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for (k, t) in key.iter().zip(noi_dung) {
        let k = chuan_key(k);
        if let Some(t) = t.as_ref().filter(|t| !t.is_empty()) {
            if k.is_empty() {
                continue;
            }
            match out.iter_mut().find(|(x, _)| *x == k) {
                Some(cap) => cap.1 = t.clone(),
                None => out.push((k, t.clone())),
            }
        }
    }
    out
}

struct Token {
    bat_dau: usize,
    key: Vec<u16>,
    goc: Vec<u16>,
}

/// Token '/key' kết thúc đúng tại `den`: đứng đầu chuỗi hoặc sau khoảng trắng, sau '/' không còn '/' hay khoảng trắng.
fn token_truoc(v: &[u16], den: usize) -> Option<Token> {
    let mut i = den;
    while i > 0 && !trang16(v[i - 1]) {
        i -= 1;
    }
    let tok = &v[i..den];
    if tok.len() < 2 || tok[0] != b'/' as u16 || tok[1..].contains(&(b'/' as u16)) {
        return None;
    }
    Some(Token { bat_dau: i, key: tok[1..].to_vec(), goc: tok.to_vec() })
}

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct KetQuaMoRong {
    pub text: String,
    pub caret: f64,
    pub key: String,
    pub goc: String,
    pub noi_dung: String,
    pub bat_dau: f64,
    pub phim: String,
}

/// `moRong`: vừa gõ dấu cách/xuống dòng sau '/key' có trong map → thay. `map` là map đầy đủ (đã gồm viết tắt có sẵn).
pub fn mo_rong(text: &str, caret: f64, map: &[(String, String)]) -> Option<KetQuaMoRong> {
    let v = u16_cua(text);
    if !(caret >= 2.0 && caret <= v.len() as f64) || caret.fract() != 0.0 {
        return None;
    }
    let caret = caret as usize;
    let phim = v[caret - 1];
    if phim != b' ' as u16 && phim != b'\n' as u16 {
        return None;
    }
    let tk = token_truoc(&v, caret - 1)?;
    let key = chu_cua(&tk.key).to_lowercase();
    let noi_dung = &map.iter().find(|(k, _)| *k == key)?.1;
    let nd16 = u16_cua(noi_dung);
    let mut moi = v[..tk.bat_dau].to_vec();
    moi.extend_from_slice(&nd16);
    moi.push(phim);
    moi.extend_from_slice(&v[caret..]);
    Some(KetQuaMoRong {
        text: chu_cua(&moi),
        caret: (tk.bat_dau + nd16.len() + 1) as f64,
        key,
        goc: chu_cua(&tk.goc),
        noi_dung: noi_dung.clone(),
        bat_dau: tk.bat_dau as f64,
        phim: chu_cua(&[phim]),
    })
}

/// `moRongKhiGui`: khi lưu, mục cuối là '/key' có trong map thì thay (bỏ khoảng trắng cuối). Không khớp → None (giữ chuỗi gốc).
pub fn mo_rong_khi_gui(text: &str, map: &[(String, String)]) -> Option<String> {
    let v = u16_cua(text);
    let mut het = v.len();
    while het > 0 && trang16(v[het - 1]) {
        het -= 1;
    }
    let mut thu = v[..het].to_vec();
    thu.push(b' ' as u16);
    let r = mo_rong(&chu_cua(&thu), (het + 1) as f64, map)?;
    let mut t = u16_cua(&r.text);
    t.pop();
    Some(chu_cua(&t))
}

#[derive(Serialize, Debug)]
pub struct ChuVaCaret {
    pub text: String,
    pub caret: f64,
}

/// `hoanTac`: trả lại '/key' + phím kích hoạt nếu đoạn đã thay còn nguyên chỗ cũ.
pub fn hoan_tac(text: &str, bat_dau: f64, noi_dung: &str, goc: &str, phim: &str) -> Option<ChuVaCaret> {
    let v = u16_cua(text);
    let nd = u16_cua(noi_dung);
    let het = bat_dau + nd.len() as f64;
    let mut can = nd.clone();
    can.extend(u16_cua(phim));
    if cat(&v, bat_dau, Some(het + 1.0)) != can.as_slice() {
        return None;
    }
    let g = u16_cua(goc);
    let mut moi = cat(&v, 0.0, Some(bat_dau)).to_vec();
    moi.extend_from_slice(&g);
    moi.extend(u16_cua(phim));
    moi.extend_from_slice(cat(&v, het + 1.0, None));
    Some(ChuVaCaret { text: chu_cua(&moi), caret: bat_dau + g.len() as f64 + 1.0 })
}

#[derive(Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct GoiY {
    /// Thứ tự của mục trong danh sách đưa vào (phía JavaScript lấy lại nội dung gốc theo số này).
    pub i: usize,
    pub key: String,
    pub bat_dau: f64,
}

/// `goiY`: đang gõ '/' + ≥1 ký tự → tối đa `toi_da` mục có key bắt đầu bằng chữ đang gõ, xếp theo key.
/// `key[i]` là String(key ?? ''), `co_noi_dung[i]` là nội dung có "thật" (truthy) không.
pub fn goi_y(text: &str, caret: f64, key: &[String], co_noi_dung: &[bool], toi_da: f64) -> Vec<GoiY> {
    let v = u16_cua(text);
    if !(caret >= 2.0 && caret <= v.len() as f64) {
        return vec![];
    }
    // caret lẻ: JS cắt theo slice (làm tròn về 0) nhưng vẫn quét từ caret — với số lẻ text[i-1] là undefined.
    if caret.fract() != 0.0 {
        return vec![];
    }
    let Some(tk) = token_truoc(&v, caret as usize) else { return vec![] };
    let q = chu_cua(&tk.key).to_lowercase();
    let mut out: Vec<GoiY> = Vec::new();
    for (i, (k, co)) in key.iter().zip(co_noi_dung).enumerate() {
        let k = chuan_key(k);
        if !k.is_empty() && *co && k.starts_with(&q) {
            out.push(GoiY { i, key: k, bat_dau: tk.bat_dau as f64 });
        }
    }
    out.sort_by(|a, b| a.key.encode_utf16().cmp(b.key.encode_utf16()));
    let het = vi_tri_cat(out.len(), toi_da);
    out.truncate(het);
    out
}

/// `chenGoiY`: thay đoạn từ vị trí '/' đến caret bằng nội dung + dấu cách.
pub fn chen_goi_y(text: &str, caret: f64, vi_tri: f64, noi_dung: &str) -> ChuVaCaret {
    let v = u16_cua(text);
    let nd = u16_cua(noi_dung);
    let mut moi = cat(&v, 0.0, Some(vi_tri)).to_vec();
    moi.extend_from_slice(&nd);
    moi.push(b' ' as u16);
    moi.extend_from_slice(cat(&v, caret, None));
    ChuVaCaret { text: chu_cua(&moi), caret: vi_tri + nd.len() as f64 + 1.0 }
}

#[cfg(test)]
mod kiem {
    use super::*;

    fn m() -> Vec<(String, String)> {
        vec![("kmdm".into(), "Khí máu động mạch".into()), ("t".into(), "07:05".into())]
    }

    #[test]
    fn chuan_hoa_key() {
        assert_eq!(chuan_key(" /KM DM "), "kmdm");
        assert_eq!(chuan_key("a/b"), "a/b");
        assert_eq!(chuan_key("  ab"), "ab");
    }

    #[test]
    fn thay_khi_go_dau_cach() {
        let r = mo_rong("làm /KMDM ", 10.0, &m()).unwrap();
        assert_eq!(r.text, "làm Khí máu động mạch ");
        assert_eq!(r.caret, 22.0);
        assert_eq!(r.goc, "/KMDM");
        assert!(mo_rong("8/10 ", 5.0, &m()).is_none());
        assert!(mo_rong("x/kmdm ", 7.0, &m()).is_none());
        assert!(mo_rong("/khong ", 7.0, &m()).is_none());
    }

    #[test]
    fn thay_khi_luu_va_hoan_tac() {
        assert_eq!(mo_rong_khi_gui("làm /kmdm  ", &m()).as_deref(), Some("làm Khí máu động mạch"));
        assert_eq!(mo_rong_khi_gui("làm kmdm", &m()), None);
        let r = mo_rong("/t ", 3.0, &m()).unwrap();
        let h = hoan_tac(&r.text, r.bat_dau, &r.noi_dung, &r.goc, &r.phim).unwrap();
        assert_eq!((h.text.as_str(), h.caret), ("/t ", 3.0));
    }

    #[test]
    fn dem_vi_tri_theo_utf16() {
        // '😀' chiếm 2 đơn vị UTF-16 như JavaScript
        let r = mo_rong("😀 /t ", 6.0, &m()).unwrap();
        assert_eq!((r.text.as_str(), r.caret, r.bat_dau), ("😀 07:05 ", 9.0, 3.0));
    }
}
