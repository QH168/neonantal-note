//! Gộp dữ liệu khi nhập file sao lưu (bản Rust của src/lib/merge.js).
//! Rust chỉ quyết định dòng nào được ghi; chính các dòng (mọi ô của chúng) vẫn do JavaScript giữ nguyên vẹn,
//! nên không ô nào bị rơi khi đi qua Rust.

use crate::js::p2;
use serde::Serialize;
use std::collections::HashMap;

pub const BACKUP_FORMAT: &str = "ghichu-sosinh-backup";
pub const BACKUP_VERSION: f64 = 1.0;

#[derive(Serialize, Debug, PartialEq)]
pub struct KetQuaGop {
    /// Số thứ tự các dòng trong file cần ghi, theo đúng thứ tự trong file.
    pub ghi: Vec<u32>,
    pub added: u32,
    pub updated: u32,
    pub skipped: u32,
}

/// "Bản sửa sau cùng thắng". `local_*`: dòng trên máy có id là chuỗi (trùng id thì dòng sau thắng như Map.set).
/// `vao_id[i]`: id của dòng thứ i trong file nếu là chuỗi, None nếu dòng hỏng (bỏ qua).
/// `updatedAt` đã đổi sang số (thiếu → 0).
pub fn gop(local_id: &[String], local_moi: &[f64], vao_id: &[Option<String>], vao_moi: &[f64]) -> KetQuaGop {
    let mut tren_may: HashMap<&str, f64> = HashMap::with_capacity(local_id.len());
    for (id, t) in local_id.iter().zip(local_moi) {
        tren_may.insert(id.as_str(), *t);
    }
    let mut kq = KetQuaGop { ghi: Vec::new(), added: 0, updated: 0, skipped: 0 };
    for (i, (id, t)) in vao_id.iter().zip(vao_moi).enumerate() {
        let Some(id) = id else {
            kq.skipped += 1;
            continue;
        };
        match tren_may.get(id.as_str()) {
            None => {
                kq.ghi.push(i as u32);
                kq.added += 1;
            }
            Some(cu) if t > cu => {
                kq.ghi.push(i as u32);
                kq.updated += 1;
            }
            Some(_) => kq.skipped += 1, // bản trên máy mới hơn hoặc bằng → giữ nguyên
        }
    }
    kq
}

/// Tình trạng một bảng trong file: 0 = không có, 1 = là mảng, 2 = hỏng.
pub fn kiem_file(co_du_lieu: bool, format: Option<&str>, version: f64, co_bang: bool, bang: &[String], tinh_trang: &[u8]) -> Option<String> {
    if !co_du_lieu || format != Some(BACKUP_FORMAT) {
        return Some("File không phải bản sao lưu của app này.".into());
    }
    if version > BACKUP_VERSION {
        return Some("File được tạo từ phiên bản app mới hơn. Hãy cập nhật app trước.".into());
    }
    if !co_bang {
        return Some("File thiếu dữ liệu.".into());
    }
    for (t, s) in bang.iter().zip(tinh_trang) {
        if *s == 2 {
            return Some(format!("Bảng {t} trong file bị lỗi."));
        }
    }
    None
}

/// Tên file: ghichu_2026-10-19_2255_iphone.json
pub fn ten_file(y: i64, m: i64, d: i64, gio: i64, phut: i64, nhan: &str) -> String {
    let sach: String = nhan.to_lowercase().chars().filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '-').collect();
    let duoi = if sach.is_empty() { String::new() } else { format!("_{sach}") };
    format!("ghichu_{y}-{}-{}_{}{}{duoi}.json", p2(m), p2(d), p2(gio), p2(phut))
}

#[cfg(test)]
mod kiem {
    use super::*;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn ban_sua_sau_cung_thang() {
        let k = gop(&s(&["a", "b"]), &[10.0, 10.0], &[Some("a".into()), Some("b".into()), Some("c".into()), None], &[11.0, 10.0, 0.0, 0.0]);
        assert_eq!(k, KetQuaGop { ghi: vec![0, 2], added: 1, updated: 1, skipped: 2 });
    }

    #[test]
    fn nhap_hai_lan_khong_doi() {
        let k = gop(&s(&["a"]), &[5.0], &[Some("a".into())], &[5.0]);
        assert_eq!((k.ghi.len(), k.skipped), (0, 1));
    }

    #[test]
    fn kiem_dinh_dang() {
        assert!(kiem_file(true, Some(BACKUP_FORMAT), 1.0, true, &s(&["tasks"]), &[1]).is_none());
        assert!(kiem_file(true, Some("khac"), 1.0, true, &[], &[]).unwrap().contains("không phải"));
        assert!(kiem_file(true, Some(BACKUP_FORMAT), 2.0, true, &[], &[]).unwrap().contains("mới hơn"));
        assert_eq!(kiem_file(true, Some(BACKUP_FORMAT), f64::NAN, true, &s(&["rooms"]), &[2]).unwrap(), "Bảng rooms trong file bị lỗi.");
    }

    #[test]
    fn ten_file_sao_luu() {
        assert_eq!(ten_file(2026, 10, 19, 22, 55, "iPhone"), "ghichu_2026-10-19_2255_iphone.json");
        assert_eq!(ten_file(2026, 1, 2, 3, 4, ""), "ghichu_2026-01-02_0304.json");
    }
}
