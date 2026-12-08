//! Xem 2 ngày và giao tour (bản Rust của các luật trong src/lib/hai-ngay.js).
//! Rust làm luật: chuẩn mã/chữ, tên phòng ngắn, đọc cân, mức tăng giảm cân, ghép bé hai ngày, thứ tự thẻ và việc,
//! soạn văn bản giao tour. JavaScript lắp thẻ (giữ chính các dòng bé/việc gốc) và đổi giờ máy.

use crate::danh_sach::{so_sanh_be, KhoaBe};
use crate::js::{cat_trang, gop_trang, so_sanh_locale};
use crate::ngay::{ngay_thang, ngay_thang_nam};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use unicode_normalization::UnicodeNormalization;

/// `chuanMa`: NFC, bỏ khoảng trắng hai đầu.
pub fn chuan_ma(s: &str) -> String {
    cat_trang(&s.nfc().collect::<String>()).to_string()
}

/// `khoaMa`: chuanMa rồi chữ thường.
pub fn khoa_ma(s: &str) -> String {
    chuan_ma(s).to_lowercase()
}

/// `chuanChu`: chuanMa, gộp khoảng trắng, chữ thường.
pub fn chuan_chu(s: &str) -> String {
    gop_trang(&chuan_ma(s)).to_lowercase()
}

/// 'Phòng 1' → 'P1' chỉ khi tên đúng dạng "Phòng <số>"; tên khác giữ nguyên (đã chuẩn mã).
pub fn ten_phong_ngan(ten: &str) -> String {
    let s = chuan_ma(ten);
    if let Some(so) = s.strip_prefix("Phòng ") {
        if !so.is_empty() && so.chars().all(|c| c.is_ascii_digit()) {
            return format!("P{so}");
        }
    }
    s
}

/// Cân nặng đưa vào: là số (của JS) hay chữ.
#[derive(Deserialize)]
pub struct Can {
    pub la_so: bool,
    pub so: f64,
    pub chu: String,
}

/// Đọc cân thành gram: số nguyên 100..9999, có thể có chữ g cuối. Không đoán: lạ thì None.
pub fn doc_can(v: &Can) -> Option<i64> {
    let n = if v.la_so {
        v.so
    } else {
        let mut s = cat_trang(&v.chu);
        if let Some(bo_g) = s.strip_suffix(['g', 'G']) {
            s = bo_g.trim_end_matches(crate::js::la_khoang_trang);
        }
        if s.is_empty() || s.len() > 5 || !s.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
        s.parse::<f64>().ok()?
    };
    if n.fract() == 0.0 && (100.0..=9999.0).contains(&n) { Some(n as i64) } else { None }
}

#[derive(Serialize, Debug, PartialEq)]
pub struct TangGiam {
    pub gram: i64,
    pub huong: String,
    pub text: String,
}

/// Mức tăng giảm cân = hôm nay − hôm qua, chỉ khi cả hai đọc được.
pub fn muc_tang_giam_can(qua: &Can, nay: &Can) -> Option<TangGiam> {
    let (a, b) = (doc_can(qua)?, doc_can(nay)?);
    let gram = b - a;
    Some(if gram > 0 {
        TangGiam { gram, huong: "tang".into(), text: format!("tăng {gram} g") }
    } else if gram < 0 {
        TangGiam { gram, huong: "giam".into(), text: format!("giảm {} g", -gram) }
    } else {
        TangGiam { gram: 0, huong: "khong-doi".into(), text: "không đổi".into() }
    })
}

/// Khoá xếp việc của một bé: order, createdAt (đã `|| 0` và đổi số), id.
#[derive(Deserialize)]
pub struct KhoaViecBe {
    pub order: f64,
    pub tao: f64,
    pub id: String,
}

/// `soViecTrongBe`: order → createdAt → id (localeCompare).
pub fn so_sanh_viec_be(a: &KhoaViecBe, b: &KhoaViecBe) -> f64 {
    let x = a.order - b.order;
    if x != 0.0 && !x.is_nan() {
        return x;
    }
    let t = a.tao - b.tao;
    if t != 0.0 && !t.is_nan() {
        return t;
    }
    so_sanh_locale(&a.id, &b.id) as f64
}

/// Phần chữ của ngày sinh để so khi không đọc được thành ngày: chữ thường, chỉ giữ 0-9 a-z.
pub fn chu_so_ngay_sinh(raw: &str) -> String {
    raw.to_lowercase().chars().filter(|c| c.is_ascii_digit() || c.is_ascii_lowercase()).collect()
}

#[derive(Deserialize)]
pub struct NgaySinhSo {
    pub t: Option<f64>,
    pub s: String,
}

/// Một dòng bé để ghép: khoá phòng + mã (None nếu không mã), ngày sinh để so (None nếu không ghi), khoá xếp.
#[derive(Deserialize)]
pub struct DongGhep {
    pub khoa: Option<String>,
    pub ngay_sinh: Option<NgaySinhSo>,
    pub be: KhoaBe,
}

fn cung_ngay_sinh(x: &Option<NgaySinhSo>, y: &Option<NgaySinhSo>) -> bool {
    match (x, y) {
        (Some(x), Some(y)) => match (x.t, y.t) {
            (Some(a), Some(b)) => a == b,
            _ => x.s == y.s,
        },
        _ => true, // một bên không ghi thì không có gì để so
    }
}

fn xep(ds: &[DongGhep]) -> Vec<usize> {
    let mut v: Vec<usize> = (0..ds.len()).collect();
    v.sort_by(|&a, &b| {
        let x = so_sanh_be(&ds[a].be, &ds[b].be);
        x.partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal)
    });
    v
}

/// Ghép bé hôm qua (q) với hôm nay (h): cùng phòng + mã, mỗi bên đúng một dòng mang khoá đó, ngày sinh không khác.
/// Trả các cặp (số thứ tự hôm qua hoặc -1, số thứ tự hôm nay hoặc -1): trước theo thứ tự bé hôm qua, rồi bé hôm nay còn lại.
pub fn ghep(q: &[DongGhep], h: &[DongGhep]) -> Vec<(i32, i32)> {
    fn dem(ds: &[DongGhep]) -> HashMap<&str, u32> {
        let mut m: HashMap<&str, u32> = HashMap::new();
        for p in ds {
            if let Some(k) = &p.khoa {
                *m.entry(k.as_str()).or_insert(0) += 1;
            }
        }
        m
    }
    let (dem_q, dem_h) = (dem(q), dem(h));
    let mut h_duy_nhat: HashMap<&str, usize> = HashMap::new();
    for (i, p) in h.iter().enumerate() {
        if let Some(k) = &p.khoa {
            if dem_h.get(k.as_str()) == Some(&1) {
                h_duy_nhat.insert(k.as_str(), i);
            }
        }
    }
    let mut cap: Vec<(i32, i32)> = Vec::new();
    // Đánh dấu theo mã dòng (như bản cũ dùng Set các id), không theo số thứ tự.
    let mut da_dung: std::collections::HashSet<&str> = std::collections::HashSet::new();
    for i in xep(q) {
        let p = &q[i];
        let mut doi = match &p.khoa {
            Some(k) if dem_q.get(k.as_str()) == Some(&1) => h_duy_nhat.get(k.as_str()).copied(),
            _ => None,
        };
        if let Some(j) = doi {
            if !cung_ngay_sinh(&p.ngay_sinh, &h[j].ngay_sinh) {
                doi = None;
            }
        }
        if let Some(j) = doi {
            da_dung.insert(h[j].be.id.as_str());
        }
        cap.push((i as i32, doi.map_or(-1, |j| j as i32)));
    }
    for j in xep(h) {
        if !da_dung.contains(h[j].be.id.as_str()) {
            cap.push((-1, j as i32));
        }
    }
    cap
}

/// Khoá xếp thẻ: thứ tự phòng, có dòng hôm nay không, khoá bé gốc.
#[derive(Deserialize)]
pub struct KhoaThe {
    pub phong: f64,
    pub co_nay: bool,
    pub be: KhoaBe,
}

pub fn so_sanh_the(a: &KhoaThe, b: &KhoaThe) -> f64 {
    if a.phong != b.phong {
        return a.phong - b.phong;
    }
    if a.co_nay != b.co_nay {
        return if a.co_nay { -1.0 } else { 1.0 };
    }
    so_sanh_be(&a.be, &b.be)
}

/// Một thẻ cho văn bản giao tour (các trường đã có trong thẻ của JS).
#[derive(Deserialize)]
pub struct TheGiao {
    pub nhom: String,
    pub ten_ngan: String,
    pub ma: String,
    pub moi_dem_qua: bool,
    pub gio_vao: String,
    pub pma: Option<String>,
    pub wt: String,
    pub tang_giam: Option<(i64, String)>,
    pub chi_co_hom_qua: bool,
    pub chi_co_hom_nay: bool,
    pub viec: Vec<String>,
    pub ghi_chu_nay: String,
    pub ghi_chu_qua: String,
}

const TIEU_DE_NHOM: [(&str, &str); 3] =
    [("beMoi", "BÉ MỚI ĐÊM QUA"), ("viecConLai", "VIỆC CÒN TỪ HÔM QUA"), ("beOnDinh", "BÉ ỔN ĐỊNH")];

fn dong_giao_tour(t: &TheGiao, co_ghi_chu: bool) -> Vec<String> {
    let mut phan = vec![t.ten_ngan.clone(), if t.ma.is_empty() { "Chưa có mã".into() } else { t.ma.clone() }];
    if t.moi_dem_qua && !t.gio_vao.is_empty() {
        phan.push(format!("vào {}", t.gio_vao));
    }
    if let Some(pma) = &t.pma {
        phan.push(pma.clone());
    }
    if !t.wt.is_empty() {
        let tg = match &t.tang_giam {
            Some((g, text)) if *g != 0 => format!(", {text}"),
            _ => String::new(),
        };
        phan.push(format!("{} g{tg}", t.wt));
    }
    if t.chi_co_hom_qua {
        phan.push("chưa có trong danh sách hôm nay".into());
    }
    if t.chi_co_hom_nay {
        phan.push("mới vào hôm nay".into());
    }
    let mut lines = vec![phan.join(" - ")];
    for v in &t.viec {
        lines.push(format!("- {}", chuan_ma(v)));
    }
    if co_ghi_chu {
        let nay = chuan_ma(&t.ghi_chu_nay);
        let qua = chuan_ma(&t.ghi_chu_qua);
        if !nay.is_empty() {
            lines.push(format!("Ghi chú: {nay}"));
        }
        if !qua.is_empty() && chuan_chu(&qua) != chuan_chu(&nay) {
            lines.push(format!("Ghi chú hôm qua: {qua}"));
        }
    }
    lines
}

/// Văn bản giao tour. `bat` = [beMoi, viecConLai, beOnDinh, ghiChu].
pub fn soan_giao_tour(the: &[TheGiao], hom_qua: &str, hom_nay: &str, so_viec_con: f64, bat: [bool; 4]) -> String {
    let nam = |s: &str| s.encode_utf16().take(4).collect::<Vec<u16>>();
    let dau = format!(
        "GIAO TOUR {} - {}",
        if nam(hom_qua) != nam(hom_nay) { ngay_thang_nam(hom_qua) } else { ngay_thang(hom_qua) },
        ngay_thang_nam(hom_nay)
    );
    if the.is_empty() {
        return format!("{dau}\nChưa có bé trong 2 ngày.");
    }
    let so_moi = the.iter().filter(|t| t.nhom == "beMoi").count();
    let mut khoi = vec![format!("{dau}\n{} bé. {so_moi} mới đêm qua. {so_viec_con} việc còn lại.", the.len())];
    for (k, (ma, tieu_de)) in TIEU_DE_NHOM.iter().enumerate() {
        if !bat[k] {
            continue;
        }
        let ds: Vec<&TheGiao> = the.iter().filter(|t| t.nhom == *ma).collect();
        if ds.is_empty() {
            continue;
        }
        let mut lines = vec![tieu_de.to_string()];
        for t in ds {
            lines.extend(dong_giao_tour(t, bat[3]));
        }
        khoi.push(lines.join("\n"));
    }
    khoi.join("\n\n")
}

#[cfg(test)]
mod kiem {
    use super::*;

    fn chu(s: &str) -> Can {
        Can { la_so: false, so: 0.0, chu: s.into() }
    }

    #[test]
    fn doc_can_va_tang_giam() {
        assert_eq!(doc_can(&chu("1850 g")), Some(1850));
        assert_eq!(doc_can(&chu("1850G")), Some(1850));
        assert_eq!(doc_can(&chu("1,85")), None);
        assert_eq!(doc_can(&chu("50")), None);
        assert_eq!(muc_tang_giam_can(&chu("1850"), &chu("1870")).unwrap().text, "tăng 20 g");
        assert_eq!(muc_tang_giam_can(&chu("1850"), &chu("1810")).unwrap().text, "giảm 40 g");
        assert!(muc_tang_giam_can(&chu(""), &chu("1810")).is_none());
    }

    #[test]
    fn phong_ngan() {
        assert_eq!(ten_phong_ngan(" Phòng 12 "), "P12");
        assert_eq!(ten_phong_ngan("Pho\u{300}ng 3"), "P3");
        assert_eq!(ten_phong_ngan("Phòng NICU"), "Phòng NICU");
    }
}
