//! Tổng hợp y lệnh nhiều ngày (bản Rust của tongHopNhieuNgay trong src/lib/tong-hop.js).
//! Phía JavaScript lọc bé trong khoảng, chọn phòng cần hiện (phongChoXem), tính tuổi từng dòng; Rust nhóm, xếp và soạn chữ.

use crate::danh_sach::{so_ngay_khoang, so_sanh_be, KhoaBe};
use crate::js::{cat_trang, nho_hon};
use crate::ngay::{ngay_thang, ngay_thang_nam};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct ViecDong {
    pub text: String,
    pub done: bool,
}

/// Một dòng bé trong khoảng.
#[derive(Deserialize)]
pub struct DongBe {
    pub exam: String,
    /// Số thứ tự phòng của bé trong danh sách phòng cần hiện.
    pub phong: u32,
    /// String(p.code || '') (chưa cắt khoảng trắng).
    pub ma: String,
    pub pma: Option<String>,
    pub can: Option<String>,
    pub ghi_chu: Option<String>,
    pub viec: Vec<ViecDong>,
    pub khoa: KhoaBe,
}

#[derive(Deserialize)]
pub struct DauVao {
    pub tu: String,
    pub den: String,
    pub ten_phong: Vec<String>,
    pub dong: Vec<DongBe>,
    pub theo_ngay: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KetQua {
    pub so_ngay: f64,
    pub so_luot: u32,
    pub so_ma_giuong: u32,
    pub so_be_chua_co_ma: u32,
    pub text: String,
}

struct Dong<'a> {
    goc: &'a DongBe,
    ma: String,
    noi: String,
    ghi_chu: String,
}

fn dau_so(a: f64) -> std::cmp::Ordering {
    if a < 0.0 {
        std::cmp::Ordering::Less
    } else if a > 0.0 {
        std::cmp::Ordering::Greater
    } else {
        std::cmp::Ordering::Equal
    }
}

fn so_dong(a: &Dong, b: &Dong) -> f64 {
    if nho_hon(&a.goc.exam, &b.goc.exam) {
        -1.0
    } else if nho_hon(&b.goc.exam, &a.goc.exam) {
        1.0
    } else {
        so_sanh_be(&a.goc.khoa, &b.goc.khoa)
    }
}

/// Tách thành các đoạn toàn chữ số ASCII / không chữ số (`/\d+|\D+/g`), theo đơn vị UTF-16.
fn tach_so(s: &str) -> Vec<Vec<u16>> {
    let mut out: Vec<Vec<u16>> = Vec::new();
    for u in s.encode_utf16() {
        let so = (b'0' as u16..=b'9' as u16).contains(&u);
        match out.last_mut() {
            Some(cuoi) if (b'0' as u16..=b'9' as u16).contains(&cuoi[0]) == so => cuoi.push(u),
            _ => out.push(vec![u]),
        }
    }
    out
}

/// So sánh tự nhiên, không phân biệt hoa thường: G2 trước G10.
pub fn so_tu_nhien(a: &str, b: &str) -> f64 {
    let ta = tach_so(&a.to_lowercase());
    let tb = tach_so(&b.to_lowercase());
    let la_so = |x: &Vec<u16>| (b'0' as u16..=b'9' as u16).contains(&x[0]);
    let gia_tri = |x: &Vec<u16>| String::from_utf16_lossy(x).parse::<f64>().unwrap_or(f64::NAN);
    for i in 0..ta.len().min(tb.len()) {
        let (x, y) = (&ta[i], &tb[i]);
        if x == y {
            continue;
        }
        if la_so(x) && la_so(y) {
            let n = gia_tri(x) - gia_tri(y);
            if n != 0.0 && !n.is_nan() {
                return n;
            }
            if x.len() != y.len() {
                return x.len() as f64 - y.len() as f64;
            }
            continue;
        }
        return if x < y { -1.0 } else { 1.0 };
    }
    ta.len() as f64 - tb.len() as f64
}

pub fn tong_hop(v: &DauVao) -> KetQua {
    let so_ngay = so_ngay_khoang(&v.tu, &v.den);
    let ten = |i: u32| v.ten_phong[i as usize].to_uppercase();

    let dong: Vec<Dong> = v
        .dong
        .iter()
        .map(|p| {
            let noi_dung = if p.viec.is_empty() {
                "Tiếp tục y lệnh cũ".to_string()
            } else {
                p.viec
                    .iter()
                    .map(|t| format!("{}{}", t.text, if t.done { "" } else { " (chưa xong)" }))
                    .collect::<Vec<_>>()
                    .join("; ")
            };
            let mut phan: Vec<String> = Vec::new();
            if let Some(pma) = &p.pma {
                phan.push(pma.clone());
            }
            if let Some(can) = &p.can {
                phan.push(format!("{can} g"));
            }
            phan.push(noi_dung);
            let ghi_chu = p
                .ghi_chu
                .as_deref()
                .map(cat_trang)
                .filter(|g| !g.is_empty())
                .map(|g| format!("Ghi chú: {g}"))
                .unwrap_or_default();
            Dong { goc: p, ma: cat_trang(&p.ma).to_string(), noi: phan.join(" - "), ghi_chu }
        })
        .collect();
    let dong_lines = |d: &Dong, truoc: &str| -> Vec<String> {
        let mut l = vec![format!("{truoc}{}", d.noi)];
        if !d.ghi_chu.is_empty() {
            l.push(d.ghi_chu.clone());
        }
        l
    };

    // Nhóm theo phòng + mã (bé không mã: mỗi dòng một nhóm), theo thứ tự đã xếp
    let mut xep: Vec<usize> = (0..dong.len()).collect();
    xep.sort_by(|&a, &b| dau_so(so_dong(&dong[a], &dong[b])));
    let mut nhom: Vec<(u32, String, Option<String>, Vec<usize>)> = Vec::new(); // (phòng, mã, khoá mã thường, các dòng)
    for &i in &xep {
        let d = &dong[i];
        let khoa = if d.ma.is_empty() { None } else { Some(d.ma.to_lowercase()) };
        let co = khoa.as_ref().and_then(|k| nhom.iter().position(|g| g.0 == d.goc.phong && g.2.as_ref() == Some(k)));
        match co {
            Some(g) => nhom[g].3.push(i),
            None => nhom.push((d.goc.phong, d.ma.clone(), khoa, vec![i])),
        }
    }
    let so_be_chua_co_ma = dong.iter().filter(|d| d.ma.is_empty()).count() as u32;
    let mut kq = KetQua {
        so_ngay,
        so_luot: dong.len() as u32,
        so_ma_giuong: nhom.len() as u32,
        so_be_chua_co_ma,
        text: String::new(),
    };
    if dong.is_empty() {
        kq.text = "Chưa có bệnh nhân trong khoảng này.".into();
        return kq;
    }

    let nam = |s: &str| s.encode_utf16().take(4).collect::<Vec<u16>>();
    let khac = nam(&v.tu) != nam(&v.den);
    let dau = format!(
        "TỔNG HỢP {} - {}",
        if khac { ngay_thang_nam(&v.tu) } else { ngay_thang(&v.tu) },
        ngay_thang_nam(&v.den)
    );
    let mut khoi: Vec<String> = Vec::new();

    if v.theo_ngay {
        let mut cac_ngay: Vec<&str> = Vec::new();
        for d in &dong {
            if !cac_ngay.contains(&d.goc.exam.as_str()) {
                cac_ngay.push(&d.goc.exam);
            }
        }
        cac_ngay.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
        for ngay in cac_ngay {
            let mut trong_ngay: Vec<usize> = (0..dong.len()).filter(|&i| dong[i].goc.exam == ngay).collect();
            trong_ngay.sort_by(|&a, &b| dau_so(so_sanh_be(&dong[a].goc.khoa, &dong[b].goc.khoa)));
            let mut dau_ngay = true;
            for r in 0..v.ten_phong.len() as u32 {
                let trong_phong: Vec<usize> = trong_ngay.iter().copied().filter(|&i| dong[i].goc.phong == r).collect();
                if trong_phong.is_empty() {
                    continue;
                }
                let mut lines: Vec<String> = Vec::new();
                if dau_ngay {
                    lines.push(format!("NGÀY {}", ngay_thang(ngay)));
                    dau_ngay = false;
                }
                lines.push(ten(r));
                for i in trong_phong {
                    let d = &dong[i];
                    let truoc = format!("{}: ", if d.ma.is_empty() { "Chưa có mã" } else { &d.ma });
                    lines.extend(dong_lines(d, &truoc));
                }
                khoi.push(lines.join("\n"));
            }
        }
    } else {
        let mut ds: Vec<usize> = (0..nhom.len()).collect();
        ds.sort_by(|&a, &b| {
            let (a, b) = (&nhom[a], &nhom[b]);
            let v = if a.0 != b.0 {
                a.0 as f64 - b.0 as f64
            } else if a.1.is_empty() != b.1.is_empty() {
                if !a.1.is_empty() { -1.0 } else { 1.0 }
            } else if !a.1.is_empty() {
                so_tu_nhien(&a.1, &b.1)
            } else {
                so_dong(&dong[a.3[0]], &dong[b.3[0]])
            };
            dau_so(v)
        });
        for g in ds {
            let g = &nhom[g];
            let mut lines = vec![format!("{} - {}", ten(g.0), if g.1.is_empty() { "Chưa có mã" } else { &g.1 })];
            for &i in &g.3 {
                let d = &dong[i];
                lines.extend(dong_lines(d, &format!("{}: ", ngay_thang(&d.goc.exam))));
            }
            khoi.push(lines.join("\n"));
        }
    }

    kq.text = format!("{dau}\n\n{}", khoi.join("\n\n"));
    kq
}

#[cfg(test)]
mod kiem {
    use super::*;

    #[test]
    fn so_tu_nhien_g2_truoc_g10() {
        assert!(so_tu_nhien("G2", "g10") < 0.0);
        assert!(so_tu_nhien("G10", "G2") > 0.0);
        assert!(so_tu_nhien("G02", "G2") > 0.0);
        assert_eq!(so_tu_nhien("ab", "AB"), 0.0);
    }
}
