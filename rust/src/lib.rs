//! Lõi tính toán của app Ghi chú Sơ sinh (giai đoạn 1 chuyển sang Rust, bác sĩ duyệt 08/12/2026).
//!
//! Cách nối: giao diện React gọi các hàm trong src/lib/*.js như cũ; các tệp đó chuyển lời gọi sang đây
//! qua src/lib/rust.js. Rust không đọc đồng hồ, không đọc cơ sở dữ liệu, không gửi gì ra mạng:
//! phía JavaScript đưa sẵn "hôm nay" và dữ liệu cần tính vào.

pub mod gop;
pub mod js;
pub mod lam_sang;
pub mod ngay;
pub mod viet_tat;

use ngay::Ngay;
use serde::Serialize;
use wasm_bindgen::prelude::*;

fn ra_js<T: Serialize>(v: &T) -> Result<JsValue, JsError> {
    v.serialize(&serde_wasm_bindgen::Serializer::json_compatible())
        .map_err(|e| JsError::new(&e.to_string()))
}

fn vao<T: serde::de::DeserializeOwned>(v: JsValue) -> Result<T, JsError> {
    serde_wasm_bindgen::from_value(v).map_err(|e| JsError::new(&e.to_string()))
}

fn ngay(y: i32, m: i32, d: i32) -> Ngay {
    Ngay { y: y as i64, m: m as i64, d: d as i64 }
}

// ---------- Ngày tháng (src/lib/dates.js) ----------

#[wasm_bindgen]
pub fn ngay_lam_viec(y: i32, m: i32, d: i32, gio: i32, phut: i32, moc: f64) -> String {
    ngay::ngay_lam_viec(ngay(y, m, d), gio as i64, phut as i64, moc)
}

#[wasm_bindgen]
pub fn cong_ngay(iso: &str, n: f64) -> String {
    ngay::cong_ngay(iso, n)
}

#[wasm_bindgen]
pub fn ngay_thang(iso: &str) -> String {
    ngay::ngay_thang(iso)
}

#[wasm_bindgen]
pub fn ngay_thang_nam(iso: &str) -> String {
    ngay::ngay_thang_nam(iso)
}

#[wasm_bindgen]
pub fn ngay_dai(y: i32, m: i32, d: i32) -> String {
    ngay::ngay_dai(ngay(y, m, d))
}

// ---------- Tính tuần tuổi, tổng hợp y lệnh (src/lib/clinical.js) ----------

#[wasm_bindgen]
pub fn doc_tuoi_thai(ga: &str) -> Result<JsValue, JsError> {
    match lam_sang::doc_tuoi_thai(ga) {
        Some(g) => ra_js(&g),
        None => Ok(JsValue::NULL),
    }
}

#[wasm_bindgen]
pub fn ghi_tuoi_thai(ga: &str) -> String {
    lam_sang::ghi_tuoi_thai(ga)
}

/// Trả [năm, tháng, ngày] hoặc chuỗi lỗi.
#[wasm_bindgen]
pub fn doc_ngay_sinh(dob: &str, y: i32, m: i32, d: i32) -> Result<JsValue, JsError> {
    match lam_sang::doc_ngay_sinh(dob, ngay(y, m, d)) {
        Ok(n) => ra_js(&[n.y, n.m, n.d]),
        Err(e) => Ok(JsValue::from_str(&e)),
    }
}

#[wasm_bindgen]
pub fn tinh_tuoi(ga: &str, dob: &str, y: i32, m: i32, d: i32) -> Result<JsValue, JsError> {
    ra_js(&lam_sang::tinh_tuoi(ga, dob, ngay(y, m, d)))
}

#[wasm_bindgen]
pub fn ngay_tinh_tuoi(exam: Option<String>, ngay_tao: Option<String>) -> Option<String> {
    lam_sang::ngay_tinh_tuoi(exam.as_deref(), ngay_tao.as_deref())
}

#[wasm_bindgen]
pub fn tuoi_cua_dong(
    ga: &str,
    dob: &str,
    exam: Option<String>,
    ngay_tao: Option<String>,
    y: i32,
    m: i32,
    d: i32,
) -> Result<JsValue, JsError> {
    ra_js(&lam_sang::tuoi_cua_dong(ga, dob, exam.as_deref(), ngay_tao.as_deref(), ngay(y, m, d)))
}

#[wasm_bindgen]
pub fn soan_tong_hop(phong: JsValue, y: i32, m: i32, d: i32, ngay_truoc: bool) -> Result<String, JsError> {
    let phong: Vec<lam_sang::PhongTongHop> = vao(phong)?;
    Ok(lam_sang::soan_tong_hop(&phong, ngay(y, m, d), ngay_truoc))
}

// ---------- Viết tắt (src/lib/viet-tat.js) ----------

fn cap_map(key: Vec<String>, noi_dung: Vec<String>) -> Vec<(String, String)> {
    key.into_iter().zip(noi_dung).collect()
}

#[wasm_bindgen]
pub fn chuan_key(s: &str) -> String {
    viet_tat::chuan_key(s)
}

/// Trả [key, nội dung, key, nội dung, ...] theo thứ tự đặt vào object.
#[wasm_bindgen]
pub fn tao_map(key: Vec<String>, noi_dung: JsValue) -> Result<Vec<String>, JsError> {
    let noi_dung: Vec<Option<String>> = vao(noi_dung)?;
    Ok(viet_tat::tao_map(&key, &noi_dung).into_iter().flat_map(|(k, t)| [k, t]).collect())
}

#[wasm_bindgen]
pub fn mo_rong(text: &str, caret: f64, key: Vec<String>, noi_dung: Vec<String>) -> Result<JsValue, JsError> {
    match viet_tat::mo_rong(text, caret, &cap_map(key, noi_dung)) {
        Some(r) => ra_js(&r),
        None => Ok(JsValue::NULL),
    }
}

#[wasm_bindgen]
pub fn mo_rong_khi_gui(text: &str, key: Vec<String>, noi_dung: Vec<String>) -> Option<String> {
    viet_tat::mo_rong_khi_gui(text, &cap_map(key, noi_dung))
}

#[wasm_bindgen]
pub fn hoan_tac(text: &str, bat_dau: f64, noi_dung: &str, goc: &str, phim: &str) -> Result<JsValue, JsError> {
    match viet_tat::hoan_tac(text, bat_dau, noi_dung, goc, phim) {
        Some(r) => ra_js(&r),
        None => Ok(JsValue::NULL),
    }
}

#[wasm_bindgen]
pub fn goi_y(text: &str, caret: f64, key: Vec<String>, co_noi_dung: Vec<u8>, toi_da: f64) -> Result<JsValue, JsError> {
    let co: Vec<bool> = co_noi_dung.into_iter().map(|x| x != 0).collect();
    ra_js(&viet_tat::goi_y(text, caret, &key, &co, toi_da))
}

#[wasm_bindgen]
pub fn chen_goi_y(text: &str, caret: f64, vi_tri: f64, noi_dung: &str) -> Result<JsValue, JsError> {
    ra_js(&viet_tat::chen_goi_y(text, caret, vi_tri, noi_dung))
}

// ---------- Gộp sao lưu (src/lib/merge.js) ----------

#[wasm_bindgen]
pub fn gop_dong(local_id: Vec<String>, local_moi: Vec<f64>, vao_id: JsValue, vao_moi: Vec<f64>) -> Result<JsValue, JsError> {
    let vao_id: Vec<Option<String>> = vao(vao_id)?;
    ra_js(&gop::gop(&local_id, &local_moi, &vao_id, &vao_moi))
}

#[wasm_bindgen]
pub fn kiem_file_sao_luu(co_du_lieu: bool, format: Option<String>, version: f64, co_bang: bool, bang: Vec<String>, tinh_trang: Vec<u8>) -> Option<String> {
    gop::kiem_file(co_du_lieu, format.as_deref(), version, co_bang, &bang, &tinh_trang)
}

#[wasm_bindgen]
pub fn ten_file_sao_luu(y: i32, m: i32, d: i32, gio: i32, phut: i32, nhan: &str) -> String {
    gop::ten_file(y as i64, m as i64, d as i64, gio as i64, phut as i64, nhan)
}
