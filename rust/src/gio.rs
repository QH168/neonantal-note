//! Tab Giờ (src/lib/gio.js): đọc giờ gõ vào, giờ trùng, chia giờ nhanh, gộp phút, chỗ trống, thanh giờ.
//!
//! Giờ là số phút 0–1439 tính từ 00:00; -1 = không có giờ. Mốc ngày làm việc `moc` đã được JS chuẩn hoá
//! (chuanHoaMoc). Khoảng người khác dùng đưa vào dạng phẳng [tu, den, buoc, tu, den, buoc, …]
//! (tu/den = -1 khi không phải giờ, buoc đã chuẩn 1–60). Kết quả trả chỉ số dòng để JS giữ chính dòng gốc.

use crate::js::{cat_trang, la_khoang_trang};
use serde::Serialize;

pub const NGAY: i32 = 1440;

pub fn co_gio(t: i32) -> bool {
    (0..NGAY).contains(&t)
}

pub fn thu_tu(t: i32, moc: i32) -> i32 {
    if t < moc { t + NGAY } else { t }
}

#[derive(Clone, Copy)]
pub struct Khoang {
    pub tu: i32,
    pub den: i32,
    pub buoc: i32,
}

pub fn doc_khoang(phang: &[i32]) -> Vec<Khoang> {
    phang.chunks_exact(3).map(|c| Khoang { tu: c[0], den: c[1], buoc: c[2].max(1) }).collect()
}

pub fn khoang_hop_le(k: &Khoang, moc: i32) -> bool {
    co_gio(k.tu) && co_gio(k.den) && thu_tu(k.den, moc) >= thu_tu(k.tu, moc)
}

pub fn trong_khoang(t: i32, k: &Khoang, moc: i32) -> bool {
    if !co_gio(t) || !khoang_hop_le(k, moc) {
        return false;
    }
    let x = thu_tu(t, moc);
    let a = thu_tu(k.tu, moc);
    x >= a && x <= thu_tu(k.den, moc) && (x - a) % k.buoc == 0
}

/// Chữ → phút. -2 = rỗng (null), -1 = sai (NaN).
/// Nhận: '815', '0815', '8:15', '08h15', '8H15', '08.15' → 495; '8', '08', '8h' → 480.
pub fn doc_gio(chu: &str) -> i32 {
    let s: Vec<char> = cat_trang(chu).chars().collect();
    if s.is_empty() {
        return -2;
    }
    let so = |c: &[char]| c.iter().fold(0i32, |a, x| a * 10 + (*x as i32 - '0' as i32));
    let chu_so = |c: &char| c.is_ascii_digit();
    // Phần số đầu (1–2 chữ số), rồi khoảng trắng.
    let mut i = 0;
    while i < s.len() && chu_so(&s[i]) {
        i += 1;
    }
    let mut kq: Option<(i32, i32)> = None;
    if (1..=2).contains(&i) {
        let h = so(&s[..i]);
        let mut j = i;
        while j < s.len() && la_khoang_trang(s[j]) {
            j += 1;
        }
        if j == s.len() {
            kq = Some((h, 0));
        } else if matches!(s[j], ':' | 'h' | 'H' | '.') {
            let tach = s[j];
            let mut k = j + 1;
            while k < s.len() && la_khoang_trang(s[k]) {
                k += 1;
            }
            if s.len() - k == 2 && s[k..].iter().all(chu_so) {
                kq = Some((h, so(&s[k..])));
            } else if matches!(tach, 'h' | 'H') && k == s.len() && j + 1 == s.len() {
                // '8h', '8 h': chữ h ở cuối, không có khoảng trắng sau.
                kq = Some((h, 0));
            }
        }
    } else if (3..=4).contains(&i) && i == s.len() {
        kq = Some((so(&s[..i - 2]), so(&s[i - 2..])));
    }
    match kq {
        Some((h, m)) if h <= 23 && m <= 59 => h * 60 + m,
        _ => -1,
    }
}

/// Mã giường ngoài tab Khám: bỏ khoảng trắng đầu/cuối, viết hoa, chỉ A–Z, 0–9, '-', 1–8 ký tự. Sai → ''.
pub fn ma_khac_hop_le(s: &str) -> String {
    let v = cat_trang(s).to_uppercase();
    let dung = !v.is_empty() && v.len() <= 8 && v.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'-');
    if dung { v } else { String::new() }
}

/// Các phút đã dùng của khoảng (giờ đồng hồ). Khoảng không hợp lệ → [].
pub fn phut_khoang(k: &Khoang, moc: i32) -> Vec<i32> {
    if !khoang_hop_le(k, moc) {
        return vec![];
    }
    let mut kq = vec![];
    let mut x = thu_tu(k.tu, moc);
    while x <= thu_tu(k.den, moc) {
        kq.push(x % NGAY);
        x += k.buoc;
    }
    kq
}

/// Nhóm id: hai dòng cùng nhóm (≥ 0) là cùng một id. -1 = không bằng id nào (id thiếu hoặc NaN).
fn khac_id(nhom: i32, q: i32) -> bool {
    q < 0 || nhom != q
}

#[derive(Serialize, Default)]
pub struct LoiGio {
    pub be: Vec<usize>,
    pub khoang: Vec<usize>,
}

pub fn loi_gio(gio: i32, q: i32, dong: &[i32], nhom_dong: &[i32], khoang: &[Khoang], nhom_khoang: &[i32], moc: i32) -> LoiGio {
    let mut kq = LoiGio::default();
    if !co_gio(gio) {
        return kq;
    }
    for (i, g) in dong.iter().enumerate() {
        if khac_id(nhom_dong[i], q) && co_gio(*g) && *g == gio {
            kq.be.push(i);
        }
    }
    for (i, k) in khoang.iter().enumerate() {
        if khac_id(nhom_khoang[i], q) && trong_khoang(gio, k, moc) {
            kq.khoang.push(i);
        }
    }
    kq
}

/// Bảng phút bận theo vị trí trong ngày làm việc (0 = đúng mốc): chỉ các khoảng hợp lệ.
fn bang_khoang(khoang: &[Khoang], moc: i32) -> Vec<u8> {
    let mut ban = vec![0u8; NGAY as usize];
    for k in khoang {
        if !khoang_hop_le(k, moc) {
            continue;
        }
        let mut x = thu_tu(k.tu, moc);
        while x <= thu_tu(k.den, moc) {
            ban[(x - moc) as usize] = 1;
            x += k.buoc;
        }
    }
    ban
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PhanBo {
    pub hop_le: bool,
    /// Giờ của từng bé theo thứ tự chọn; -1 = thiếu giờ.
    pub gio: Vec<i32>,
    pub bo: Vec<i32>,
    pub dau: i32,
    pub cuoi: i32,
}

/// Chia giờ nhanh. so_be = số bé được chọn (đã bỏ trùng). den: -2 = đến hết ngày làm việc, -1 = sai.
/// dong_chon[i] = vị trí bé của dòng i trong lượt chọn, -1 = dòng ngoài lượt chọn.
pub fn phan_bo_gio(tu: i32, den: i32, buoc: i32, so_be: usize, dong: &[i32], dong_chon: &[i32], khoang: &[Khoang], moc: i32) -> PhanBo {
    let hong = PhanBo { hop_le: false, gio: vec![-1; so_be], bo: vec![], dau: -1, cuoi: -1 };
    if !co_gio(tu) {
        return hong;
    }
    let den = if den == -2 { (moc + NGAY - 1) % NGAY } else { den };
    if !co_gio(den) || thu_tu(den, moc) < thu_tu(tu, moc) {
        return hong;
    }
    let dau = thu_tu(tu, moc);
    let cuoi = thu_tu(den, moc);
    let khoang_ban = bang_khoang(khoang, moc);
    let mut ban_co_dinh = vec![0u8; NGAY as usize];
    let mut gio_cu: Vec<i32> = vec![-1; so_be];
    for (i, g) in dong.iter().enumerate() {
        if !co_gio(*g) {
            continue;
        }
        if dong_chon[i] >= 0 {
            gio_cu[dong_chon[i] as usize] = *g;
        } else {
            ban_co_dinh[(thu_tu(*g, moc) - moc) as usize] = 1;
        }
    }
    let mut thieu_giu = vec![false; so_be];
    loop {
        let mut ban: Vec<u8> = khoang_ban.iter().zip(&ban_co_dinh).map(|(a, b)| a | b).collect();
        for (j, giu) in thieu_giu.iter().enumerate() {
            if *giu {
                ban[(thu_tu(gio_cu[j], moc) - moc) as usize] = 1;
            }
        }
        let mut gio = vec![-1; so_be];
        let mut bo = vec![];
        let mut p = dau;
        for g in gio.iter_mut() {
            while p <= cuoi && ban[(p - moc) as usize] != 0 {
                bo.push(p % NGAY);
                p += 1;
            }
            if p > cuoi {
                continue;
            }
            *g = p % NGAY;
            p += buoc;
        }
        let mut them = false;
        for j in 0..so_be {
            if gio[j] < 0 && gio_cu[j] >= 0 && !thieu_giu[j] {
                thieu_giu[j] = true;
                them = true;
            }
        }
        if them {
            continue;
        }
        let ds: Vec<i32> = gio.iter().filter(|g| **g >= 0).map(|g| thu_tu(*g, moc)).collect();
        let dau = ds.iter().min().map_or(-1, |x| x % NGAY);
        let cuoi = ds.iter().max().map_or(-1, |x| x % NGAY);
        return PhanBo { hop_le: true, gio, bo, dau, cuoi };
    }
}

/// Gộp các phút liền nhau (theo thứ tự ngày làm việc) thành đoạn; trả phẳng [tu, den, …].
pub fn gop_phut(mang: &[i32], moc: i32) -> Vec<i32> {
    let mut xs: Vec<i32> = mang.iter().filter(|t| co_gio(**t)).map(|t| thu_tu(*t, moc)).collect();
    xs.sort_unstable();
    xs.dedup();
    let mut kq: Vec<(i32, i32)> = vec![];
    for x in xs {
        match kq.last_mut() {
            Some(c) if x == c.1 + 1 => c.1 = x,
            _ => kq.push((x, x)),
        }
    }
    kq.into_iter().flat_map(|(a, b)| [a % NGAY, b % NGAY]).collect()
}

fn cac_moc(dong: &[i32], khoang: &[Khoang], moc: i32) -> Vec<i32> {
    let mut xs: Vec<i32> = dong.iter().filter(|g| co_gio(**g)).map(|g| thu_tu(*g, moc)).collect();
    for k in khoang {
        if khoang_hop_le(k, moc) {
            xs.push(thu_tu(k.tu, moc));
            xs.push(thu_tu(k.den, moc));
        }
    }
    xs
}

/// Giờ đầu và giờ cuối: [] khi không có gì, ngược lại [dau, cuoi].
pub fn dau_cuoi(dong: &[i32], khoang: &[Khoang], moc: i32) -> Vec<i32> {
    let xs = cac_moc(dong, khoang, moc);
    match (xs.iter().min(), xs.iter().max()) {
        (Some(a), Some(z)) => vec![a % NGAY, z % NGAY],
        _ => vec![],
    }
}

/// Các đoạn trống nằm giữa các giờ/khoảng đã có, dài ít nhất toi_thieu phút; trả phẳng [tu, den, …].
pub fn khoang_trong(dong: &[i32], khoang: &[Khoang], moc: i32, toi_thieu: f64) -> Vec<i32> {
    let xs = cac_moc(dong, khoang, moc);
    let (Some(&dau), Some(&cuoi)) = (xs.iter().min(), xs.iter().max()) else { return vec![] };
    let mut ban = bang_khoang(khoang, moc);
    for g in dong {
        if co_gio(*g) {
            ban[(thu_tu(*g, moc) - moc) as usize] = 1;
        }
    }
    let mut kq = vec![];
    let mut tu: Option<i32> = None;
    for x in dau..=cuoi + 1 {
        let trong = x <= cuoi && ban[(x - moc) as usize] == 0;
        if trong && tu.is_none() {
            tu = Some(x);
        }
        if !trong && let Some(a) = tu {
            if (x - a) as f64 >= toi_thieu {
                kq.push(a % NGAY);
                kq.push((x - 1) % NGAY);
            }
            tu = None;
        }
    }
    kq
}

const RONG_KHOI_CO_CHU: f64 = 0.16;
const BUOC_NHAN: [i32; 8] = [5, 10, 15, 30, 60, 120, 180, 360];

#[derive(Serialize)]
pub struct Nhip {
    pub gio: i32,
    pub left: f64,
    pub rong: f64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Khoi {
    pub i: usize,
    pub left: f64,
    pub rong: f64,
    pub co_nhan: bool,
    pub nhip: Vec<Nhip>,
}

#[derive(Serialize)]
pub struct Vach {
    pub i: usize,
    pub left: f64,
    pub rong: f64,
    pub trung: bool,
}

#[derive(Serialize)]
pub struct Tam {
    pub i: usize,
    pub left: f64,
    pub rong: f64,
}

#[derive(Serialize)]
pub struct MocNhan {
    pub gio: i32,
    pub left: f64,
    pub cho: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Thanh {
    pub co_gio: bool,
    pub dau: i32,
    pub cuoi: i32,
    pub tong: i32,
    pub khoi: Vec<Khoi>,
    pub vach: Vec<Vach>,
    pub tam: Vec<Tam>,
    pub moc: Vec<MocNhan>,
}

/// Phần tính của thanh giờ (vị trí là % chiều rộng thanh). du_kien = giờ xem trước (-1 = không phải giờ).
pub fn thanh_gio(dong: &[i32], nhom_dong: &[i32], khoang: &[Khoang], nhom_khoang: &[i32], moc: i32, du_kien: &[i32]) -> Thanh {
    let xs = cac_moc(dong, khoang, moc);
    let (Some(&dau), Some(&cuoi)) = (xs.iter().min(), xs.iter().max()) else {
        return Thanh { co_gio: false, dau: -1, cuoi: -1, tong: 0, khoi: vec![], vach: vec![], tam: vec![], moc: vec![] };
    };
    let tong = cuoi + 1 - dau;
    let x = |v: i32| ((v - dau) as f64 / tong as f64) * 100.0;
    let rong = |a: i32, z: i32| ((z + 1 - a) as f64 / tong as f64) * 100.0;
    let mut khoi = vec![];
    for (i, k) in khoang.iter().enumerate() {
        if !khoang_hop_le(k, moc) {
            continue;
        }
        let a = thu_tu(k.tu, moc);
        let z = thu_tu(k.den, moc);
        let r = rong(a, z);
        let nhip = if k.buoc > 1 {
            phut_khoang(k, moc)
                .into_iter()
                .map(|g| {
                    let v = thu_tu(g, moc);
                    Nhip { gio: g, left: x(v), rong: rong(v, v) }
                })
                .collect()
        } else {
            vec![]
        };
        khoi.push(Khoi { i, left: x(a), rong: r, co_nhan: r / 100.0 >= RONG_KHOI_CO_CHU, nhip });
    }
    let mut vach = vec![];
    for (i, g) in dong.iter().enumerate() {
        if !co_gio(*g) {
            continue;
        }
        let v = thu_tu(*g, moc);
        let trung = {
            let l = loi_gio(*g, nhom_dong[i], dong, nhom_dong, khoang, nhom_khoang, moc);
            !l.be.is_empty() || !l.khoang.is_empty()
        };
        vach.push(Vach { i, left: x(v), rong: rong(v, v), trung });
    }
    let mut tam = vec![];
    for (i, g) in du_kien.iter().enumerate() {
        if !co_gio(*g) {
            continue;
        }
        let v = thu_tu(*g, moc);
        if v >= dau && v <= cuoi {
            tam.push(Tam { i, left: x(v), rong: rong(v, v) });
        }
    }
    let mut nhan = vec![MocNhan { gio: dau % NGAY, left: 0.0, cho: "dau" }];
    let buoc = BUOC_NHAN.iter().copied().find(|p| tong as f64 / *p as f64 <= 4.0).unwrap_or(360);
    // Math.ceil((dau + 1) / buoc) * buoc với số dương.
    let mut v = (dau + 1 + buoc - 1) / buoc * buoc;
    while v < cuoi {
        if x(v) > 24.0 && x(v) < 76.0 {
            nhan.push(MocNhan { gio: v % NGAY, left: x(v), cho: "giua" });
        }
        v += buoc;
    }
    if cuoi > dau {
        nhan.push(MocNhan { gio: cuoi % NGAY, left: 100.0, cho: "cuoi" });
    }
    Thanh { co_gio: true, dau: dau % NGAY, cuoi: cuoi % NGAY, tong, khoi, vach, tam, moc: nhan }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doc_gio_cac_kieu() {
        for (s, v) in [
            ("815", 495), ("0815", 495), ("8:15", 495), ("08h15", 495), ("8H15", 495), ("08.15", 495),
            ("8", 480), ("08", 480), ("8h", 480), (" 8 h ", 480), ("8 : 15", 495), ("", -2), ("   ", -2),
            ("24", -1), ("8:60", -1), ("8h5", -1), ("12345", -1), ("8.", -1), ("8:", -1), ("h", -1), ("0", 0), ("2359", 1439),
        ] {
            assert_eq!(doc_gio(s), v, "{s:?}");
        }
    }

    #[test]
    fn chia_gio_nhay_qua_cho_ban() {
        // Mốc 07h00, chia 3 bé từ 08h00 cách 1; 08h01 đã có khoảng người khác.
        let k = doc_khoang(&[481, 481, 1]);
        let r = phan_bo_gio(480, -2, 1, 3, &[], &[], &k, 420);
        assert!(r.hop_le);
        assert_eq!(r.gio, vec![480, 482, 483]);
        assert_eq!(r.bo, vec![481]);
        assert_eq!((r.dau, r.cuoi), (480, 483));
    }
}
