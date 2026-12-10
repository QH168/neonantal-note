//! Tab Khoa: quy định, quy trình và ngày bắt đầu áp dụng (bác sĩ yêu cầu viết bằng Rust 10/12/2026).
//! Mỗi quy định có nhiều bản; mỗi bản có ngày bắt đầu riêng ("tu"), chưa rõ ngày thì None.
//! Ngày là chuỗi 'YYYY-MM-DD' nên so chữ cũng là so ngày. "Hôm nay" do JavaScript đưa vào.

use crate::js::{cat_trang, la_khoang_trang};
use crate::ngay::{doc_iso, ngay_thang_nam};
use serde::{Deserialize, Serialize};
use unicode_normalization::UnicodeNormalization;

#[derive(Deserialize, Clone, Debug, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct Ban {
    pub tu: Option<String>,
    pub nd: String,
    pub tep: Vec<String>,
    pub ten_tep: Vec<String>,
}

#[derive(Deserialize, Clone, Debug, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct QuyDinh {
    /// "qt" = quy trình, còn lại = quy định.
    pub loai: String,
    pub ten: String,
    pub chu_de: String,
    pub nguon: String,
    pub nhac: bool,
    /// Ngày ngừng áp dụng (từ ngày này không còn áp dụng).
    pub den: Option<String>,
    pub ban: Vec<Ban>,
}

/// Vị trí của một dòng: quy định thứ mấy, bản thứ mấy.
#[derive(Serialize, Clone, Copy, Debug, PartialEq)]
pub struct Dong {
    pub qd: usize,
    pub ban: usize,
}

#[derive(Serialize, Debug, Default, PartialEq)]
pub struct DanhSach {
    /// Chưa rõ ngày.
    pub cho: Vec<Dong>,
    /// Sắp áp dụng, ngày xa nhất ở trên (gần vạch "Hôm nay" là ngày gần nhất).
    pub sap: Vec<Dong>,
    /// Đang áp dụng, mới nhất ở trên.
    pub dang: Vec<Dong>,
    pub het: Vec<Dong>,
}

pub fn ten_loai(loai: &str) -> &'static str {
    if loai == "qt" { "Quy trình" } else { "Quy định" }
}

/// 'YYYY-MM-DD' có thật trên lịch (30/02 là sai).
pub fn ngay_hop_le(iso: &str) -> bool {
    iso.len() == 10 && doc_iso(iso).is_some_and(|n| n.iso() == iso)
}

/// Chữ thường, bỏ dấu tiếng Việt, để tìm không cần gõ dấu.
pub fn bo_dau(s: &str) -> String {
    s.to_lowercase()
        .nfd()
        .filter(|c| !('\u{300}'..='\u{36F}').contains(c))
        .map(|c| if c == 'đ' { 'd' } else { c })
        .collect()
}

impl QuyDinh {
    pub fn da_ngung(&self, ngay: &str) -> bool {
        self.den.as_deref().is_some_and(|d| d <= ngay)
    }

    /// Bản đang áp dụng ở ngày đã cho: bản bắt đầu muộn nhất trong các bản đã tới ngày.
    pub fn ban_luc(&self, ngay: &str) -> Option<usize> {
        if self.da_ngung(ngay) {
            return None;
        }
        self.ban_cuoi(|tu| tu <= ngay)
    }

    fn ban_cuoi(&self, dat: impl Fn(&str) -> bool) -> Option<usize> {
        self.ban
            .iter()
            .enumerate()
            .filter_map(|(i, b)| b.tu.as_deref().filter(|t| dat(t)).map(|t| (t, i)))
            .max()
            .map(|(_, i)| i)
    }

    fn khop(&self, loc: &str, tu_tim: &[String]) -> bool {
        if !loc.is_empty() && self.loai != loc {
            return false;
        }
        if tu_tim.is_empty() {
            return true;
        }
        let mut chu = vec![ten_loai(&self.loai).to_string(), self.ten.clone(), self.chu_de.clone(), self.nguon.clone()];
        for b in &self.ban {
            chu.push(b.nd.clone());
            chu.extend(b.ten_tep.iter().cloned());
            chu.extend(b.tu.as_deref().map(ngay_thang_nam));
        }
        let dong = bo_dau(&chu.join(" "));
        tu_tim.iter().all(|t| dong.contains(t.as_str()))
    }
}

fn tach_tu(tim: &str) -> Vec<String> {
    bo_dau(tim).split(la_khoang_trang).filter(|t| !t.is_empty()).map(String::from).collect()
}

/// Chia danh sách thành các nhóm. `xem` có ngày: chỉ trả nhóm `dang`, là những gì áp dụng đúng ngày đó.
pub fn danh_sach(qd: &[QuyDinh], loc: &str, tim: &str, xem: Option<&str>, nay: &str) -> DanhSach {
    let tu_tim = tach_tu(tim);
    let ngay = xem.unwrap_or(nay);
    let mut kq = DanhSach::default();
    for (i, q) in qd.iter().enumerate().filter(|(_, q)| q.khop(loc, &tu_tim)) {
        if let Some(b) = q.ban_luc(ngay) {
            kq.dang.push(Dong { qd: i, ban: b });
        }
        if xem.is_some() {
            continue;
        }
        if q.da_ngung(nay) {
            let b = q.ban_cuoi(|_| true).or(if q.ban.is_empty() { None } else { Some(0) });
            kq.het.extend(b.map(|b| Dong { qd: i, ban: b }));
            continue;
        }
        for (k, b) in q.ban.iter().enumerate() {
            match b.tu.as_deref() {
                None => kq.cho.push(Dong { qd: i, ban: k }),
                // bản bắt đầu sau ngày ngừng thì không bao giờ tới lượt
                Some(t) if t > nay && q.den.as_deref().is_none_or(|d| t < d) => kq.sap.push(Dong { qd: i, ban: k }),
                _ => {}
            }
        }
    }
    let tu = |d: &Dong| qd[d.qd].ban[d.ban].tu.clone();
    kq.sap.sort_by_key(|d| std::cmp::Reverse(tu(d)));
    kq.dang.sort_by_key(|d| std::cmp::Reverse(tu(d)));
    kq.het.sort_by_key(|d| std::cmp::Reverse(qd[d.qd].den.clone()));
    kq
}

/// Quy định cần nhắc ở tab Việc: có bật nhắc và có bản bắt đầu đúng hôm nay.
pub fn nhac_hom_nay(qd: &[QuyDinh], nay: &str) -> Vec<Dong> {
    qd.iter()
        .enumerate()
        .filter(|(_, q)| q.nhac && !q.da_ngung(nay))
        .filter_map(|(i, q)| q.ban.iter().position(|b| b.tu.as_deref() == Some(nay)).map(|b| Dong { qd: i, ban: b }))
        .collect()
}

/// Kiểm ngày trước khi lưu. `bo_qua`: bản đang sửa (không tự so với chính nó). None = được.
pub fn kiem_ngay(q: &QuyDinh, bo_qua: Option<usize>, tu: Option<&str>) -> Option<String> {
    if tu.is_some_and(|t| !ngay_hop_le(t)) {
        return Some("Ngày chưa đúng. Chọn lại ngày bắt đầu.".into());
    }
    if q.ban.iter().enumerate().any(|(i, b)| Some(i) != bo_qua && b.tu.as_deref() == tu) {
        return Some(match tu {
            Some(_) => "Đã có một bản bắt đầu đúng ngày này. Chọn ngày khác.".into(),
            None => "Đã có một bản chưa rõ ngày. Đặt ngày cho bản đó trước.".into(),
        });
    }
    match (&q.den, tu) {
        (Some(d), Some(t)) if t >= d.as_str() => Some(format!("Mục này ngừng từ {}. Chọn ngày sớm hơn.", ngay_thang_nam(d))),
        _ => None,
    }
}

/// Chữ về ngày áp dụng: "Còn 5 ngày", "Áp dụng từ hôm nay"…
pub fn chu_ngay(tu: Option<&str>, nay: &str) -> String {
    let (Some(a), Some(b)) = (tu.and_then(doc_iso), doc_iso(nay)) else {
        return "Chưa rõ ngày".into();
    };
    match a.so() - b.so() {
        0 => "Áp dụng từ hôm nay".into(),
        1 => "Áp dụng từ ngày mai".into(),
        -1 => "Áp dụng từ hôm qua".into(),
        n if n > 0 => format!("Còn {n} ngày"),
        n => format!("Đã áp dụng {} ngày", -n),
    }
}

/// Các dòng nội dung không rỗng.
pub fn cac_dong(nd: &str) -> Vec<&str> {
    nd.lines().map(cat_trang).filter(|d| !d.is_empty()).collect()
}

/// Đoạn chữ để dán vào Zalo.
pub fn soan_chep(q: &QuyDinh, ban: usize) -> String {
    let Some(b) = q.ban.get(ban) else { return String::new() };
    let mut ra = vec![
        format!("{}: {}", ten_loai(&q.loai).to_uppercase(), q.ten),
        format!("Áp dụng từ: {}", b.tu.as_deref().map_or("chưa rõ ngày".into(), ngay_thang_nam)),
    ];
    let dong = cac_dong(&b.nd);
    let danh_so = q.loai == "qt" && dong.len() > 1;
    for (i, d) in dong.iter().enumerate() {
        ra.push(if danh_so { format!("{}. {d}", i + 1) } else { format!("- {d}") });
    }
    if !q.nguon.is_empty() {
        ra.push(format!("Nơi ban hành: {}", q.nguon));
    }
    if !b.ten_tep.is_empty() {
        ra.push(format!("Tệp kèm: {}", b.ten_tep.join(", ")));
    }
    ra.join("\n")
}

/// Mã các tệp còn được dùng (không lặp, theo thứ tự gặp).
pub fn tep_dang_dung(qd: &[QuyDinh]) -> Vec<String> {
    let mut ra: Vec<String> = Vec::new();
    let mut co = std::collections::HashSet::new();
    for id in qd.iter().flat_map(|q| &q.ban).flat_map(|b| &b.tep) {
        if co.insert(id.as_str()) {
            ra.push(id.clone());
        }
    }
    ra
}

#[cfg(test)]
mod kiem {
    use super::*;

    const NAY: &str = "2026-12-10";
    fn ban(tu: &str) -> Ban {
        Ban { tu: (!tu.is_empty()).then(|| tu.into()), ..Default::default() }
    }
    fn qd(ten: &str, loai: &str, ban: Vec<Ban>) -> QuyDinh {
        QuyDinh { ten: ten.into(), loai: loai.into(), ban, ..Default::default() }
    }

    #[test]
    fn ban_dung_ngay() {
        let q = qd("x", "qt", vec![ban("2026-12-15"), ban("2026-01-01"), ban("")]);
        assert_eq!(q.ban_luc("2025-12-31"), None);
        assert_eq!(q.ban_luc("2026-12-14"), Some(1));
        assert_eq!(q.ban_luc("2026-12-15"), Some(0)); // đúng ngày thì bản mới thay ngay
    }

    #[test]
    fn ngung_ap_dung() {
        let mut q = qd("x", "qt", vec![ban("2026-01-01"), ban("2027-01-01")]);
        q.den = Some(NAY.into());
        assert_eq!(q.ban_luc("2026-12-09"), Some(0)); // tra ngày cũ vẫn thấy
        assert_eq!(q.ban_luc(NAY), None);
        let ds = danh_sach(&[q], "", "", None, NAY);
        assert_eq!((ds.het.len(), ds.sap.len(), ds.dang.len()), (1, 0, 0));
    }

    #[test]
    fn chia_nhom_va_thu_tu() {
        let ds = [
            qd("a", "qt", vec![ban("2026-12-01")]),
            qd("b", "qd", vec![ban(NAY), ban("2026-12-15")]),
            qd("c", "qt", vec![ban("")]),
            qd("d", "qt", vec![ban("2026-12-24")]),
        ];
        let r = danh_sach(&ds, "", "", None, NAY);
        assert_eq!(r.dang.iter().map(|d| d.qd).collect::<Vec<_>>(), [1, 0]);
        assert_eq!(r.sap.iter().map(|d| d.qd).collect::<Vec<_>>(), [3, 1]);
        assert_eq!(r.cho, [Dong { qd: 2, ban: 0 }]);
        let r = danh_sach(&ds, "qt", "", Some("2026-12-20"), NAY);
        assert_eq!(r.dang.len(), 1);
        assert!(r.sap.is_empty() && r.cho.is_empty());
        // bản chưa rõ ngày của mục đang áp dụng vẫn phải hiện
        let r = danh_sach(&[qd("e", "qt", vec![ban("2026-01-01"), ban("")])], "", "", None, NAY);
        assert_eq!((r.dang.len(), r.cho.len()), (1, 1));
    }

    #[test]
    fn tim_khong_dau() {
        let mut q = qd("Đổi giờ thăm bé", "qd", vec![ban("2026-12-15")]);
        q.ban[0].ten_tep = vec!["Thông báo.pdf".into()];
        let co = |t: &str| !danh_sach(std::slice::from_ref(&q), "", t, None, NAY).sap.is_empty();
        assert!(co("doi gio") && co("ĐỔI") && co("15/12") && co("thong bao.pdf") && co("be  tham") && co("  "));
        assert!(!co("kangaroo"));
    }

    #[test]
    fn kiem_ngay_truoc_khi_luu() {
        let mut q = qd("x", "qt", vec![ban("2026-12-01"), ban("")]);
        assert!(kiem_ngay(&q, None, Some("2026-12-01")).is_some());
        assert!(kiem_ngay(&q, Some(0), Some("2026-12-01")).is_none());
        assert!(kiem_ngay(&q, None, None).is_some());
        assert!(kiem_ngay(&q, None, Some("2026-02-30")).is_some());
        assert!(kiem_ngay(&q, None, Some("")).is_some());
        q.den = Some("2026-12-20".into());
        assert!(kiem_ngay(&q, None, Some("2026-12-20")).unwrap().contains("20/12/2026"));
        assert!(kiem_ngay(&q, None, Some("2026-12-19")).is_none());
    }

    #[test]
    fn chu_theo_ngay() {
        assert_eq!(chu_ngay(Some("2026-12-15"), NAY), "Còn 5 ngày");
        assert_eq!(chu_ngay(Some(NAY), NAY), "Áp dụng từ hôm nay");
        assert_eq!(chu_ngay(Some("2027-01-01"), "2026-12-31"), "Áp dụng từ ngày mai");
        assert_eq!(chu_ngay(None, NAY), "Chưa rõ ngày");
    }

    #[test]
    fn chep_va_nhac() {
        let mut q = qd("Nhận bé", "qt", vec![ban(NAY)]);
        q.ban[0].nd = "Gọi trước\r\n\n  Ký phiếu ".into();
        q.nguon = "Giao ban".into();
        q.nhac = true;
        assert_eq!(soan_chep(&q, 0), "QUY TRÌNH: Nhận bé\nÁp dụng từ: 10/12/2026\n1. Gọi trước\n2. Ký phiếu\nNơi ban hành: Giao ban");
        assert_eq!(soan_chep(&q, 9), "");
        assert_eq!(nhac_hom_nay(std::slice::from_ref(&q), NAY).len(), 1);
        q.den = Some(NAY.into());
        assert!(nhac_hom_nay(&[q], NAY).is_empty());
    }

    #[test]
    fn tep_khong_lap() {
        let mut q = qd("x", "qt", vec![ban("2026-01-01"), ban(NAY)]);
        q.ban[0].tep = vec!["a".into(), "b".into()];
        q.ban[1].tep = vec!["b".into(), "c".into()];
        assert_eq!(tep_dang_dung(&[q]), ["a", "b", "c"]);
    }
}
