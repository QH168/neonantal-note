//! Ngày lịch (không múi giờ). Chép đúng cách `new Date(năm, tháng, ngày)` của JavaScript tự dồn ngày thừa
//! sang tháng sau (ví dụ 30/02 thành 02/03), để kết quả trùng với bản JavaScript cũ.

use crate::js::{cat_trang, la_so, p2};

/// Một ngày lịch: năm, tháng (1–12), ngày (1–31).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Ngay {
    pub y: i64,
    pub m: i64,
    pub d: i64,
}

/// Số ngày tính từ 01/01/1970 (thuật toán days_from_civil của Howard Hinnant, lịch Gregory kéo dài như JS).
pub fn so_ngay(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

/// Ngược lại của `so_ngay`.
pub fn tu_so_ngay(z: i64) -> Ngay {
    let z = z + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    Ngay { y, m, d }
}

impl Ngay {
    /// Giống `new Date(y, thang0, d)`: tháng tính từ 0, ngày và tháng thừa/thiếu được dồn như JS.
    /// Năm 0–99 thành 1900–1999 như JS.
    pub fn tao(y: i64, thang0: i64, d: i64) -> Ngay {
        let y = if (0..=99).contains(&y) { y + 1900 } else { y };
        let tong = y * 12 + thang0;
        let y2 = tong.div_euclid(12);
        let m2 = tong.rem_euclid(12) + 1;
        tu_so_ngay(so_ngay(y2, m2, 1) + d - 1)
    }

    pub fn so(&self) -> i64 {
        so_ngay(self.y, self.m, self.d)
    }

    pub fn cong(&self, n: i64) -> Ngay {
        tu_so_ngay(self.so() + n)
    }

    /// 0 = Chủ nhật … 6 = Thứ Bảy (giống `getDay()`).
    pub fn thu(&self) -> i64 {
        (self.so() + 4).rem_euclid(7)
    }

    /// 'YYYY-MM-DD' (giống `isoOf`).
    pub fn iso(&self) -> String {
        format!("{}-{}-{}", self.y, p2(self.m), p2(self.d))
    }
}

/// `Number(phần)` cho một phần của chuỗi ngày: rỗng thành 0, chỉ nhận chữ số. Lạ thì None (NaN trong JS).
fn so_js(s: &str) -> Option<i64> {
    let t = cat_trang(s);
    if t.is_empty() {
        return Some(0);
    }
    if t.len() > 15 || !t.chars().all(la_so) {
        return None;
    }
    t.parse().ok()
}

/// Giống `parseIso` của bản cũ: tách theo '-', lấy ba phần đầu. Không đọc được thì None (JS ra "Invalid Date").
pub fn doc_iso(iso: &str) -> Option<Ngay> {
    let mut phan = iso.split('-');
    let y = so_js(phan.next()?)?;
    let m = so_js(phan.next()?)?;
    let d = so_js(phan.next()?)?;
    Some(Ngay::tao(y, m - 1, d))
}

/// `addDays(iso, n)`.
pub fn cong_ngay(iso: &str, n: f64) -> String {
    match doc_iso(iso) {
        Some(ng) if n.is_finite() => {
            // JS: new Date(y, m, d + n) cắt phần lẻ của d + n về phía 0.
            let tong = (ng.d as f64 + n).trunc() as i64;
            Ngay::tao(ng.y, ng.m - 1, tong).iso()
        }
        _ => "NaN-NaN-NaN".into(),
    }
}

/// `fmtDM(iso)` = 'dd/mm'.
pub fn ngay_thang(iso: &str) -> String {
    match doc_iso(iso) {
        Some(ng) => format!("{}/{}", p2(ng.d), p2(ng.m)),
        None => "NaN/NaN".into(),
    }
}

/// `fmtDMY(iso)` = 'dd/mm/yyyy'.
pub fn ngay_thang_nam(iso: &str) -> String {
    match doc_iso(iso) {
        Some(ng) => format!("{}/{}/{}", p2(ng.d), p2(ng.m), ng.y),
        None => "NaN/NaN/NaN".into(),
    }
}

const THU: [&str; 7] = ["Chủ nhật", "Thứ Hai", "Thứ Ba", "Thứ Tư", "Thứ Năm", "Thứ Sáu", "Thứ Bảy"];

/// `fmtLong(d)` = 'Thứ Hai, 09/11/2026'.
pub fn ngay_dai(ng: Ngay) -> String {
    format!("{}, {}/{}/{}", THU[ng.thu() as usize], p2(ng.d), p2(ng.m), ng.y)
}

pub const MOC_MAC_DINH: i64 = 420;

/// Ngày làm việc = ngày lịch của (giờ máy − mốc). `moc` là số JS (có thể NaN): không hợp lệ thì 420.
pub fn ngay_lam_viec(hom_nay: Ngay, gio: i64, phut: i64, moc: f64) -> String {
    let moc = if moc.is_finite() && moc >= 0.0 && moc < 1440.0 { moc.floor() as i64 } else { MOC_MAC_DINH };
    let phut_trong_ngay = gio * 60 + phut;
    let lui = if phut_trong_ngay < moc { 1 } else { 0 };
    Ngay::tao(hom_nay.y, hom_nay.m - 1, hom_nay.d - lui).iso()
}

#[cfg(test)]
mod kiem {
    use super::*;

    #[test]
    fn dem_ngay_hai_chieu() {
        for z in -800_000..800_000 {
            let n = tu_so_ngay(z);
            assert_eq!(so_ngay(n.y, n.m, n.d), z);
        }
        assert_eq!(so_ngay(1970, 1, 1), 0);
    }

    #[test]
    fn don_ngay_thua_nhu_js() {
        assert_eq!(cong_ngay("2026-02-30", 0.0), "2026-03-02");
        assert_eq!(cong_ngay("2026-01-31", 1.0), "2026-02-01");
        assert_eq!(cong_ngay("2026-03-01", -1.0), "2026-02-28");
        assert_eq!(cong_ngay("2024-03-01", -1.0), "2024-02-29");
        assert_eq!(cong_ngay("2026-12-31", 1.0), "2027-01-01");
        assert_eq!(cong_ngay("abc", 1.0), "NaN-NaN-NaN");
    }

    #[test]
    fn thu_trong_tuan() {
        assert_eq!(ngay_dai(Ngay { y: 2026, m: 11, d: 9 }), "Thứ Hai, 09/11/2026");
        assert_eq!(ngay_dai(Ngay { y: 2026, m: 12, d: 6 }), "Chủ nhật, 06/12/2026");
    }

    #[test]
    fn moc_ngay_lam_viec() {
        let n = Ngay { y: 2026, m: 11, d: 5 };
        assert_eq!(ngay_lam_viec(n, 2, 30, 420.0), "2026-11-04");
        assert_eq!(ngay_lam_viec(n, 7, 0, 420.0), "2026-11-05");
        assert_eq!(ngay_lam_viec(n, 0, 0, 0.0), "2026-11-05");
        assert_eq!(ngay_lam_viec(n, 6, 59, f64::NAN), "2026-11-04");
        let dau_nam = Ngay { y: 2027, m: 1, d: 1 };
        assert_eq!(ngay_lam_viec(dau_nam, 1, 0, 420.0), "2026-12-31");
    }
}
