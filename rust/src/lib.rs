//! Lõi tính toán của app Ghi chú Sơ sinh (giai đoạn 1 chuyển sang Rust, bác sĩ duyệt 08/12/2026).
//!
//! Cách nối: giao diện React gọi các hàm trong src/lib/*.js như cũ; các tệp đó chuyển lời gọi sang đây
//! qua src/lib/rust.js. Rust không đọc đồng hồ, không đọc cơ sở dữ liệu, không gửi gì ra mạng:
//! phía JavaScript đưa sẵn "hôm nay" và dữ liệu cần tính vào.

pub mod js;
pub mod lam_sang;
pub mod ngay;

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
