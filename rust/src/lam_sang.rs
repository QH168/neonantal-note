//! Tính tuần tuổi và soạn tổng hợp y lệnh (bản Rust của src/lib/clinical.js).
//! Mọi câu chữ, cách đọc số và cách làm tròn chép đúng bản cũ; luật đã chốt xem doi-agent/QUYET_DINH_DA_CHOT.md.

use crate::js::{cat_trang, la_khoang_trang, la_so, p2};
use crate::ngay::{doc_iso, Ngay};
use serde::{Deserialize, Serialize};

/// Tuổi thai lúc sinh đã đọc được.
#[derive(Serialize, Debug, PartialEq)]
pub struct TuoiThai {
    pub w: i64,
    pub d: i64,
    pub days: i64,
}

fn so_tu(cs: &[char]) -> i64 {
    cs.iter().fold(0, |a, c| a * 10 + (*c as i64 - '0' as i64))
}

/// Đọc tuổi thai: 346, 34w6d, 34w6, 34+6, 34 6, 34.6, 34,6, 34/6, 34-6, 34 (= 34w0d); 20–45 tuần, ngày lẻ 0–6.
/// Chép đúng biểu thức `^(\d{2})\s*(?:w|\+|\.|,|\/|-|\s)?\s*(\d{1,2})?\s*d?$` của bản cũ.
pub fn doc_tuoi_thai(ga: &str) -> Option<TuoiThai> {
    let s = cat_trang(ga)
        .to_lowercase()
        .replace("tuần", "w")
        .replace("tuan", "w")
        .replace("ngày", "d")
        .replace("ngay", "d");
    let c: Vec<char> = s.chars().collect();
    let n = c.len();
    if n < 2 || !la_so(c[0]) || !la_so(c[1]) {
        return None;
    }
    let mut i = 2;
    while i < n && la_khoang_trang(c[i]) {
        i += 1;
    }
    if i < n && matches!(c[i], 'w' | '+' | '.' | ',' | '/' | '-') {
        i += 1;
    }
    while i < n && la_khoang_trang(c[i]) {
        i += 1;
    }
    let bd = i;
    while i < n && la_so(c[i]) && i - bd < 2 {
        i += 1;
    }
    let ngay_le = if i > bd { Some(so_tu(&c[bd..i])) } else { None };
    while i < n && la_khoang_trang(c[i]) {
        i += 1;
    }
    if i < n && c[i] == 'd' {
        i += 1;
    }
    if i != n {
        return None;
    }
    let w = so_tu(&c[0..2]);
    let d = ngay_le.unwrap_or(0);
    if d > 6 || w < 20 || w > 45 {
        return None;
    }
    Some(TuoiThai { w, d, days: w * 7 + d })
}

/// `gaFmt`: '34w6d' hoặc ''.
pub fn ghi_tuoi_thai(ga: &str) -> String {
    doc_tuoi_thai(ga).map(|g| format!("{}w{}d", g.w, g.d)).unwrap_or_default()
}

fn la_ngan_cach(c: char) -> bool {
    la_khoang_trang(c) || matches!(c, '/' | '-' | '.')
}

/// Một đoạn ngăn cách `\s*[\/\-.\s]\s*`: ít nhất một ký tự, toàn khoảng trắng và nhiều nhất một dấu / - .
fn qua_ngan_cach(c: &[char], i: usize) -> Option<usize> {
    let mut j = i;
    let mut dau = 0;
    while j < c.len() && la_ngan_cach(c[j]) {
        if !la_khoang_trang(c[j]) {
            dau += 1;
        }
        j += 1;
    }
    if j == i || dau > 1 { None } else { Some(j) }
}

/// Phần số của ngày sinh: (ngày, tháng, năm nếu có).
fn tach_ngay_sinh(s: &str) -> Option<(i64, i64, Option<i64>)> {
    let c: Vec<char> = s.chars().collect();
    let n = c.len();
    // Dạng 1: ^(\d{1,2})\s*[\/\-.\s]\s*(\d{1,2})(?:\s*[\/\-.\s]\s*(\d{2}|\d{4}))?$
    let dang1 = || -> Option<(i64, i64, Option<i64>)> {
        let mut i = 0;
        while i < n && la_so(c[i]) {
            i += 1;
        }
        if i == 0 || i > 2 {
            return None;
        }
        let dd = so_tu(&c[0..i]);
        let j = qua_ngan_cach(&c, i)?;
        let mut k = j;
        while k < n && la_so(c[k]) {
            k += 1;
        }
        if k == j || k - j > 2 {
            return None;
        }
        let mm = so_tu(&c[j..k]);
        if k == n {
            return Some((dd, mm, None));
        }
        let l = qua_ngan_cach(&c, k)?;
        let con = &c[l..];
        if (con.len() == 2 || con.len() == 4) && con.iter().all(|x| la_so(*x)) {
            Some((dd, mm, Some(so_tu(con))))
        } else {
            None
        }
    };
    if let Some(r) = dang1() {
        return Some(r);
    }
    // Dạng 2: ^(\d{2})(\d{2})(\d{2}|\d{4})?$
    if (n == 4 || n == 6 || n == 8) && c.iter().all(|x| la_so(*x)) {
        let nam = if n > 4 { Some(so_tu(&c[4..])) } else { None };
        return Some((so_tu(&c[0..2]), so_tu(&c[2..4]), nam));
    }
    None
}

/// `parseDob`: không ghi năm thì lấy năm nay, ra ngày tương lai thì lùi về năm trước.
pub fn doc_ngay_sinh(dob: &str, hom_nay: Ngay) -> Result<Ngay, String> {
    let s = cat_trang(dob);
    let Some((dd, mm, nam)) = tach_ngay_sinh(s) else {
        return Err("Ngày sinh nhập dạng ngày + tháng, ví dụ 0810 hoặc 08/10.".into());
    };
    let nam = nam.map(|y| if y < 100 { y + 2000 } else { y });
    let t0 = Ngay::tao(hom_nay.y, hom_nay.m - 1, hom_nay.d);
    let mut d = Ngay::tao(nam.unwrap_or(hom_nay.y), mm - 1, dd);
    if mm < 1 || mm > 12 || d.d != dd {
        return Err(format!("Ngày sinh \"{s}\" không có thật, hãy kiểm tra lại."));
    }
    if nam.is_none() && d > t0 {
        d = Ngay::tao(hom_nay.y - 1, mm - 1, dd);
    }
    if d > t0 {
        return Err("Ngày sinh đang sau ngày hôm nay, hãy kiểm tra lại.".into());
    }
    Ok(d)
}

/// Kết quả tính tuổi: { days, pma } hoặc { err }.
#[derive(Serialize, Debug, PartialEq)]
pub struct Tuoi {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub days: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pma: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub err: Option<String>,
}

impl Tuoi {
    fn loi(e: String) -> Tuoi {
        Tuoi { days: None, pma: None, err: Some(e) }
    }
}

/// `calcAge`: `ga` và `dob` là String(p.ga || '') và String(p.dob || '').
pub fn tinh_tuoi(ga: &str, dob: &str, hom_nay: Ngay) -> Tuoi {
    let Some(g) = doc_tuoi_thai(ga) else {
        let t = cat_trang(ga);
        return Tuoi::loi(if !t.is_empty() {
            format!("Chưa đọc được tuổi thai \"{t}\". Nhập ví dụ 346, 34w6d hoặc 34+6 (từ 20 đến 45 tuần).")
        } else {
            "Chưa nhập tuổi thai lúc sinh (ví dụ 346 = 34w6d).".into()
        });
    };
    if cat_trang(dob).is_empty() {
        return Tuoi::loi("Chưa nhập ngày sinh (ví dụ 0810 = 08/10).".into());
    }
    let sinh = match doc_ngay_sinh(dob, hom_nay) {
        Ok(d) => d,
        Err(e) => return Tuoi::loi(e),
    };
    let t0 = Ngay::tao(hom_nay.y, hom_nay.m - 1, hom_nay.d);
    let tuoi = t0.so() - sinh.so();
    let tong = g.days + tuoi;
    Tuoi {
        days: Some(format!("{tuoi} ngày")),
        pma: Some(format!("{}w{}d", tong.div_euclid(7), tong.rem_euclid(7))),
        err: None,
    }
}

fn la_iso(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && b.iter().enumerate().all(|(i, x)| i == 4 || i == 7 || x.is_ascii_digit())
}

/// `ngayTinhTuoi`: ngày muộn hơn giữa ngày khám và ngày lịch lúc tạo dòng.
/// `ngay_tao` là ngày lịch (giờ máy) của createdAt, do phía JavaScript đổi sẵn; None nếu createdAt không hợp lệ.
pub fn ngay_tinh_tuoi(exam: Option<&str>, ngay_tao: Option<&str>) -> Option<String> {
    let exam = exam.filter(|e| la_iso(e));
    match (exam, ngay_tao) {
        (Some(e), Some(t)) => Some(if t > e { t } else { e }.to_string()),
        (Some(e), None) => Some(e.to_string()),
        (None, t) => t.map(str::to_string),
    }
}

/// `tuoiCuaDong`: tuổi của một dòng bé đã qua, theo ngày tính tuổi của chính dòng đó.
pub fn tuoi_cua_dong(ga: &str, dob: &str, exam: Option<&str>, ngay_tao: Option<&str>, bay_gio: Ngay) -> Tuoi {
    let ngay = ngay_tinh_tuoi(exam, ngay_tao).and_then(|iso| doc_iso(&iso)).unwrap_or(bay_gio);
    tinh_tuoi(ga, dob, ngay)
}

/// Một bé trong tổng hợp y lệnh (phía JavaScript đã chia theo phòng và lọc việc chưa xong).
#[derive(Deserialize)]
pub struct BeTongHop {
    pub ma: Option<String>,
    pub can: Option<String>,
    pub ghi_chu: Option<String>,
    pub ga: String,
    pub dob: String,
    pub exam: Option<String>,
    pub ngay_tao: Option<String>,
    pub viec_con: Vec<String>,
}

#[derive(Deserialize)]
pub struct PhongTongHop {
    pub ten: String,
    pub be: Vec<BeTongHop>,
}

/// `buildSummary`: văn bản tổng hợp y lệnh.
pub fn soan_tong_hop(phong: &[PhongTongHop], bay_gio: Ngay, ngay_truoc: bool) -> String {
    let ngay = format!("{}/{}/{}", p2(bay_gio.d), p2(bay_gio.m), bay_gio.y);
    let mut khoi: Vec<String> = Vec::new();
    for r in phong.iter().filter(|r| !r.be.is_empty()) {
        let mut rb: Vec<String> = vec![r.ten.to_uppercase()];
        for (i, p) in r.be.iter().enumerate() {
            let c = if ngay_truoc {
                tuoi_cua_dong(&p.ga, &p.dob, p.exam.as_deref(), p.ngay_tao.as_deref(), bay_gio)
            } else {
                tinh_tuoi(&p.ga, &p.dob, bay_gio)
            };
            let so = if r.be.len() >= 2 { format!("{}. ", i + 1) } else { String::new() };
            let mut dau = vec![so + p.ma.as_deref().unwrap_or("Chưa có mã")];
            if c.err.is_none() {
                dau.push(c.pma.clone().unwrap_or_default());
            }
            if let Some(can) = &p.can {
                dau.push(format!("{can} g"));
            }
            if p.viec_con.is_empty() {
                dau.push("Tiếp tục y lệnh cũ".into());
            }
            if i > 0 {
                rb.push(String::new());
            }
            rb.push(dau.join(" - "));
            for t in &p.viec_con {
                rb.push(format!("- {t}"));
            }
            if let Some(g) = &p.ghi_chu {
                let g = cat_trang(g);
                if !g.is_empty() {
                    rb.push(format!("Ghi chú: {g}"));
                }
            }
        }
        khoi.push(rb.join("\n"));
    }
    if khoi.is_empty() {
        return format!(
            "KHÁM SÁNG {ngay}\nChưa có bệnh nhân trong danh sách {}",
            if ngay_truoc { "ngày này." } else { "hôm nay." }
        );
    }
    format!("KHÁM SÁNG {ngay}\n\n{}", khoi.join("\n\n"))
}

#[cfg(test)]
mod kiem {
    use super::*;

    const NAY: Ngay = Ngay { y: 2026, m: 10, d: 20 };

    #[test]
    fn doc_tuoi_thai_cac_kieu() {
        assert_eq!(doc_tuoi_thai("346"), Some(TuoiThai { w: 34, d: 6, days: 244 }));
        for s in ["34w6d", "34w6", "34+6", "34 6", "34.6", "34,6", "34/6", "34-6", "3406", "34 tuần 6 ngày", "34W6D"] {
            assert_eq!(doc_tuoi_thai(s).map(|g| g.days), Some(244), "{s}");
        }
        assert_eq!(doc_tuoi_thai("34").map(|g| g.days), Some(238));
        assert_eq!(doc_tuoi_thai("347"), None);
        assert_eq!(doc_tuoi_thai("19 0"), None);
        assert_eq!(doc_tuoi_thai("46"), None);
        assert_eq!(doc_tuoi_thai("34567"), None);
        assert_eq!(ghi_tuoi_thai("320"), "32w0d");
    }

    #[test]
    fn ca_chuan_lam_sang() {
        // doi-agent/QUYET_DINH_DA_CHOT.md: tính ngày 21/10/2026
        let ngay = Ngay { y: 2026, m: 10, d: 21 };
        let t = tinh_tuoi("25", "05/08", ngay);
        assert_eq!((t.days.as_deref(), t.pma.as_deref()), (Some("77 ngày"), Some("36w0d")));
        let t = tinh_tuoi("32w0d", "20/09", ngay);
        assert_eq!((t.days.as_deref(), t.pma.as_deref()), (Some("31 ngày"), Some("36w3d")));
        let t = tinh_tuoi("39w0d", "04/10", ngay);
        assert_eq!((t.days.as_deref(), t.pma.as_deref()), (Some("17 ngày"), Some("41w3d")));
    }

    #[test]
    fn ngay_sinh_cac_kieu() {
        for s in ["0810", "08/10", "8/10", "8-10", "8.10", "08/10/2026", "081026", "08102026", "8 / 10", "8 10 26"] {
            assert_eq!(doc_ngay_sinh(s, NAY), Ok(Ngay { y: 2026, m: 10, d: 8 }), "{s}");
        }
        assert_eq!(doc_ngay_sinh("2512", NAY), Ok(Ngay { y: 2025, m: 12, d: 25 }));
        assert!(doc_ngay_sinh("3102", NAY).unwrap_err().contains("không có thật"));
        assert!(doc_ngay_sinh("25/12/2026", NAY).unwrap_err().contains("sau ngày hôm nay"));
        assert!(doc_ngay_sinh("8//10", NAY).is_err());
        assert!(doc_ngay_sinh("08/10/", NAY).is_err());
        assert!(doc_ngay_sinh("08/10/202", NAY).is_err());
    }

    #[test]
    fn ngay_tinh_tuoi_lay_ngay_muon_hon() {
        assert_eq!(ngay_tinh_tuoi(Some("2026-11-04"), Some("2026-11-05")).as_deref(), Some("2026-11-05"));
        assert_eq!(ngay_tinh_tuoi(Some("2026-11-05"), Some("2026-11-04")).as_deref(), Some("2026-11-05"));
        assert_eq!(ngay_tinh_tuoi(Some("5/11"), Some("2026-11-04")).as_deref(), Some("2026-11-04"));
        assert_eq!(ngay_tinh_tuoi(None, None), None);
    }
}
