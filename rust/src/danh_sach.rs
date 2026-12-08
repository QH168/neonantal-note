//! Thứ tự bé, việc, lịch, phòng (bản Rust của src/lib/thu-tu.js, viec.js, lich.js, phong.js).
//! Hàm xếp thứ tự trả về THỨ TỰ (số thứ tự của từng dòng); phía JavaScript sắp lại chính các dòng gốc theo đó.

use crate::js::{cat_trang, gop_trang, nho_hon, so_sanh_locale};
use crate::ngay::{so_ngay, Ngay};
use serde::{Deserialize, Serialize};
use unicode_normalization::UnicodeNormalization;

// ---------- Thứ tự bé (thu-tu.js) ----------

/// Một bé để xếp: có `order` là số hữu hạn không, giá trị order, createdAt (không phải số → 0), id dạng chuỗi.
#[derive(Deserialize, Clone)]
pub struct KhoaBe {
    pub co: bool,
    pub order: f64,
    pub tao: f64,
    pub id: String,
}

/// `soSanhBe`: có order trước; rồi order; rồi createdAt; rồi id (so chuỗi thường).
pub fn so_sanh_be(a: &KhoaBe, b: &KhoaBe) -> f64 {
    if a.co != b.co {
        return if a.co { -1.0 } else { 1.0 };
    }
    if a.co && a.order != b.order {
        return a.order - b.order;
    }
    if a.tao != b.tao {
        return a.tao - b.tao;
    }
    if nho_hon(&a.id, &b.id) {
        -1.0
    } else if nho_hon(&b.id, &a.id) {
        1.0
    } else {
        0.0
    }
}

/// Sắp ổn định theo một hàm so sánh kiểu JavaScript (số âm / 0 / dương; NaN coi như 0).
pub fn sap_theo<T>(ds: &[T], so: impl Fn(&T, &T) -> f64) -> Vec<u32> {
    let mut chi_so: Vec<u32> = (0..ds.len() as u32).collect();
    chi_so.sort_by(|&i, &j| {
        let v = so(&ds[i as usize], &ds[j as usize]);
        if v < 0.0 {
            std::cmp::Ordering::Less
        } else if v > 0.0 {
            std::cmp::Ordering::Greater
        } else {
            std::cmp::Ordering::Equal
        }
    });
    chi_so
}

/// `orderTiepTheo`: số thứ tự sau mọi bé hiện có (bé không có order hữu hạn truyền NaN).
pub fn order_tiep_theo(orders: &[f64]) -> f64 {
    let mut max = 0.0;
    for &o in orders {
        if o.is_finite() && o > max {
            max = o;
        }
    }
    max + 1.0
}

// ---------- Việc (viec.js) ----------

pub const TAGS: [&str; 9] = ["NV", "BM", "CK", "HC", "XN", "VIP", "G", "ST", "MT"];

/// `chuanHoaTags`: chỉ giữ nhãn hợp lệ, bỏ trùng, xếp theo thứ tự TAGS.
pub fn chuan_hoa_tags(ds: &[String]) -> Vec<String> {
    TAGS.iter().filter(|t| ds.iter().any(|x| x == *t)).map(|t| t.to_string()).collect()
}

/// `batTatNhan`: bật/tắt một nhãn. Nhãn lạ: chỉ chuẩn hoá.
pub fn bat_tat_nhan(ds: &[String], nhan: Option<&str>) -> Vec<String> {
    let cur = chuan_hoa_tags(ds);
    let Some(nhan) = nhan.filter(|n| TAGS.contains(n)) else { return cur };
    let moi: Vec<String> = if cur.iter().any(|x| x == nhan) {
        cur.into_iter().filter(|x| x != nhan).collect()
    } else {
        cur.into_iter().chain([nhan.to_string()]).collect()
    };
    chuan_hoa_tags(&moi)
}

#[derive(Deserialize, Clone)]
pub struct KhoaViec {
    pub xong: bool,
    pub tao: f64,
    pub id: String,
}

/// `soSanhViec`: chưa xong trước → createdAt tăng → id (localeCompare).
pub fn so_sanh_viec(a: &KhoaViec, b: &KhoaViec) -> f64 {
    let x = (a.xong as i32 - b.xong as i32) as f64;
    if x != 0.0 {
        return x;
    }
    let t = a.tao - b.tao;
    if t != 0.0 && !t.is_nan() {
        return t;
    }
    so_sanh_locale(&a.id, &b.id) as f64
}

/// `khuHienThi`: khu cũ nào được hiện (còn việc chưa xoá mang khu đó và không trùng khu mới).
pub fn khu_cu_hien(zones: &[String], legacy: &[String], dang_dung: &[String]) -> Vec<bool> {
    legacy.iter().map(|z| !zones.contains(z) && dang_dung.contains(z)).collect()
}

/// `boDemCham`: có ≥ n lần chạm trong `cua_so` ms tính tới lần mới nhất.
pub fn bo_dem_cham(mocs: &[f64], n: f64, cua_so: f64) -> bool {
    if n < 1.0 || (mocs.len() as f64) < n {
        return false;
    }
    if n.fract() != 0.0 {
        return false; // JS: s[len - n] là undefined → NaN → false
    }
    let mut s = mocs.to_vec();
    s.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let moi = s[s.len() - 1];
    moi - s[s.len() - n as usize] <= cua_so
}

/// `themCham`: số thứ tự các mốc cũ được giữ (bỏ mốc quá cũ; cùng mốc mới tối đa 8).
pub fn them_cham(mocs: &[f64], bay_gio: f64, cua_so: f64) -> Vec<u32> {
    let giu: Vec<u32> = (0..mocs.len() as u32).filter(|&i| bay_gio - mocs[i as usize] <= cua_so).collect();
    let bo = (giu.len() + 1).saturating_sub(8);
    giu[bo.min(giu.len())..].to_vec()
}

/// `chuanTenViec`: bỏ khoảng trắng hai đầu.
pub fn chuan_ten_viec(s: &str) -> String {
    cat_trang(s).to_string()
}

// ---------- Lịch (lich.js) ----------

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ONgay {
    pub iso: String,
    pub ngay: i64,
    pub trong_thang: bool,
    pub la_chu_nhat: bool,
}

/// `taoOThang`: các hàng 7 ô của một tháng, T2 đầu tuần, CN cột cuối.
pub fn tao_o_thang(nam: i64, thang: i64) -> Vec<Vec<ONgay>> {
    let dau = Ngay::tao(nam, thang - 1, 1);
    let lui = (dau.thu() + 6) % 7;
    let so_ngay_thang = Ngay::tao(nam, thang, 0).d;
    let so_hang = (lui + so_ngay_thang + 6) / 7;
    (0..so_hang)
        .map(|h| {
            (0..7)
                .map(|c| {
                    let d = Ngay::tao(nam, thang - 1, 1 - lui + h * 7 + c);
                    ONgay { iso: d.iso(), ngay: d.d, trong_thang: d.m == thang && d.y == nam, la_chu_nhat: c == 6 }
                })
                .collect()
        })
        .collect()
}

/// Đếm theo ngày, giữ thứ tự gặp đầu tiên (như đặt khoá vào object). Ngày rỗng bị bỏ.
pub fn dem_theo_ngay(ngay: &[String]) -> Vec<(String, u32)> {
    let mut out: Vec<(String, u32)> = Vec::new();
    for d in ngay.iter().filter(|d| !d.is_empty()) {
        match out.iter_mut().find(|(k, _)| k == d) {
            Some(x) => x.1 += 1,
            None => out.push((d.clone(), 1)),
        }
    }
    out
}

/// `ngaySotGanNhat`: ngày lớn nhất trước hôm nay trong các ngày (đã lọc còn sống, chưa xong).
pub fn ngay_sot_gan_nhat(ngay: &[String], hom_nay: &str) -> Option<String> {
    let mut tot: Option<&String> = None;
    for d in ngay.iter().filter(|d| !d.is_empty()) {
        if !nho_hon(d, hom_nay) {
            continue;
        }
        if tot.is_none_or(|b| nho_hon(b, d)) {
            tot = Some(d);
        }
    }
    tot.cloned()
}

/// `chonKhoang`: 0 = {dau: iso, cuoi: null}; 1 = {dau, cuoi: dau}; 2 = {dau: iso, cuoi: dau}; 3 = {dau, cuoi: iso}.
pub fn chon_khoang(dau: Option<&str>, co_cuoi: bool, iso: Option<&str>) -> u8 {
    let Some(dau) = dau.filter(|d| !d.is_empty()) else { return 0 };
    if co_cuoi {
        return 0;
    }
    match iso {
        Some(i) if i == dau => 1,
        Some(i) if nho_hon(i, dau) => 2,
        _ => 3,
    }
}

/// `soNgayKhoang`: số ngày của khoảng a..b, tính cả hai đầu. Chuỗi hỏng → NaN.
pub fn so_ngay_khoang(a: &str, b: &str) -> f64 {
    fn doc(s: &str) -> Option<i64> {
        let mut p = s.split('-');
        let mut so = || -> Option<i64> {
            let t = cat_trang(p.next()?);
            if t.is_empty() {
                return Some(0);
            }
            if t.len() > 15 || !t.chars().all(|c| c.is_ascii_digit()) {
                return None;
            }
            t.parse().ok()
        };
        let (y, m, d) = (so()?, so()?, so()?);
        // Date.UTC(y, m - 1, d): năm 0–99 thành 1900–1999, tháng/ngày thừa được dồn
        let n = Ngay::tao(y, m - 1, 1);
        Some(so_ngay(n.y, n.m, 1) + d - 1)
    }
    match (doc(a), doc(b)) {
        (Some(x), Some(y)) => ((y - x).abs() + 1) as f64,
        _ => f64::NAN,
    }
}

// ---------- Phòng (phong.js) ----------

/// `phongXoaDuoc`: đếm bé còn sống của đúng phòng: từ hôm nay trở đi / ngày trước.
/// `ngay_kham[i]` là examDate nếu là chuỗi, None nếu không (khi đó tính là ngày trước như JS).
pub fn dem_be_phong(ngay_kham: &[Option<String>], hom_nay: &str) -> (u32, u32) {
    let (mut nay, mut truoc) = (0, 0);
    for e in ngay_kham {
        match e {
            Some(e) if !nho_hon(e, hom_nay) => nay += 1,
            _ => truoc += 1,
        }
    }
    (nay, truoc)
}

pub fn la_ngay_iso(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 10 && b[4] == b'-' && b[7] == b'-' && b.iter().enumerate().all(|(i, x)| i == 4 || i == 7 || x.is_ascii_digit())
}

/// Khoá so tên phòng: NFC, bỏ khoảng trắng hai đầu, gộp khoảng trắng, chữ thường.
pub fn khoa_ten_phong(s: &str) -> String {
    gop_trang(cat_trang(&s.nfc().collect::<String>())).to_lowercase()
}

#[derive(Deserialize)]
pub struct KhoaPhong {
    /// Dòng có thật (không null).
    pub co: bool,
    /// r.id === roomId.
    pub la_goc: bool,
    pub xoa: bool,
    pub ten: String,
    pub order: f64,
    pub id: String,
}

/// `phongDichChep`: (số thứ tự phòng đích, có đổi phòng không), hoặc None.
pub fn phong_dich_chep(ds: &[KhoaPhong]) -> Option<(u32, bool)> {
    let g = ds.iter().position(|r| r.co && r.la_goc)?;
    if !ds[g].xoa {
        return Some((g as u32, false));
    }
    let ten = khoa_ten_phong(&ds[g].ten);
    let ung: Vec<u32> = (0..ds.len() as u32)
        .filter(|&i| {
            let r = &ds[i as usize];
            r.co && !r.xoa && !r.la_goc && khoa_ten_phong(&r.ten) == ten
        })
        .collect();
    let mut tot: Option<u32> = None;
    for i in ung {
        let thang = match tot {
            None => true,
            Some(t) => {
                let (a, b) = (&ds[i as usize], &ds[t as usize]);
                let x = a.order - b.order;
                let v = if x != 0.0 && !x.is_nan() { x } else { so_sanh_locale(&a.id, &b.id) as f64 };
                v < 0.0
            }
        };
        if thang {
            tot = Some(i);
        }
    }
    tot.map(|i| (i, true))
}

#[cfg(test)]
mod kiem {
    use super::*;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn nhan_viec() {
        assert_eq!(chuan_hoa_tags(&s(&["XN", "NV", "lạ", "NV"])), s(&["NV", "XN"]));
        assert_eq!(bat_tat_nhan(&s(&["NV"]), Some("CK")), s(&["NV", "CK"]));
        assert_eq!(bat_tat_nhan(&s(&["NV", "CK"]), Some("NV")), s(&["CK"]));
    }

    #[test]
    fn lich_thang() {
        let t = tao_o_thang(2026, 11);
        assert_eq!(t[0][0].iso, "2026-10-26"); // 01/11/2026 là Chủ nhật → hàng đầu bắt đầu T2 26/10
        assert!(t[0][6].la_chu_nhat && t[0][6].trong_thang);
        assert_eq!(so_ngay_khoang("2026-12-30", "2027-01-02"), 4.0);
    }

    #[test]
    fn ten_phong() {
        assert_eq!(khoa_ten_phong("  Phòng   NICU "), "phòng nicu");
        // "ò" dựng sẵn và "o" + dấu huyền rời phải ra cùng khoá
        assert_eq!(khoa_ten_phong("Pho\u{300}ng"), khoa_ten_phong("Phòng"));
    }

    #[test]
    fn cham_hai_lan() {
        assert!(bo_dem_cham(&[1000.0, 1500.0], 2.0, 1000.0));
        assert!(!bo_dem_cham(&[0.0, 1500.0], 2.0, 1000.0));
        assert_eq!(them_cham(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0], 10.0, 1000.0), vec![2, 3, 4, 5, 6, 7, 8]);
    }
}
