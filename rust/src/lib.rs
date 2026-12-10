//! Lõi tính toán của app Ghi chú Sơ sinh (giai đoạn 1 chuyển sang Rust, bác sĩ duyệt 08/12/2026).
//!
//! Cách nối: giao diện React gọi các hàm trong src/lib/*.js như cũ; các tệp đó chuyển lời gọi sang đây
//! qua src/lib/rust.js. Rust không đọc đồng hồ, không đọc cơ sở dữ liệu, không gửi gì ra mạng:
//! phía JavaScript đưa sẵn "hôm nay" và dữ liệu cần tính vào.

pub mod danh_sach;
pub mod gio;
pub mod gop;
pub mod hai_ngay;
pub mod js;
pub mod kho_tep;
pub mod lam_sang;
pub mod ngay;
pub mod quy_dinh;
pub mod tong_hop;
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

// ---------- Thứ tự bé, việc, lịch, phòng (thu-tu.js, viec.js, lich.js, phong.js) ----------

#[wasm_bindgen]
pub fn so_sanh_be(a: JsValue, b: JsValue) -> Result<f64, JsError> {
    Ok(danh_sach::so_sanh_be(&vao(a)?, &vao(b)?))
}

#[wasm_bindgen]
pub fn sap_be(ds: JsValue) -> Result<Vec<u32>, JsError> {
    let ds: Vec<danh_sach::KhoaBe> = vao(ds)?;
    Ok(danh_sach::sap_theo(&ds, danh_sach::so_sanh_be))
}

#[wasm_bindgen]
pub fn order_tiep_theo(orders: Vec<f64>) -> f64 {
    danh_sach::order_tiep_theo(&orders)
}

#[wasm_bindgen]
pub fn chuan_hoa_tags(ds: Vec<String>) -> Vec<String> {
    danh_sach::chuan_hoa_tags(&ds)
}

#[wasm_bindgen]
pub fn bat_tat_nhan(ds: Vec<String>, nhan: Option<String>) -> Vec<String> {
    danh_sach::bat_tat_nhan(&ds, nhan.as_deref())
}

#[wasm_bindgen]
pub fn so_sanh_viec(a: JsValue, b: JsValue) -> Result<f64, JsError> {
    Ok(danh_sach::so_sanh_viec(&vao(a)?, &vao(b)?))
}

#[wasm_bindgen]
pub fn sap_viec(ds: JsValue) -> Result<Vec<u32>, JsError> {
    let ds: Vec<danh_sach::KhoaViec> = vao(ds)?;
    Ok(danh_sach::sap_theo(&ds, danh_sach::so_sanh_viec))
}

#[wasm_bindgen]
pub fn khu_cu_hien(zones: Vec<String>, legacy: Vec<String>, dang_dung: Vec<String>) -> Vec<u8> {
    danh_sach::khu_cu_hien(&zones, &legacy, &dang_dung).into_iter().map(u8::from).collect()
}

#[wasm_bindgen]
pub fn bo_dem_cham(mocs: Vec<f64>, n: f64, cua_so: f64) -> bool {
    danh_sach::bo_dem_cham(&mocs, n, cua_so)
}

#[wasm_bindgen]
pub fn them_cham(mocs: Vec<f64>, bay_gio: f64, cua_so: f64) -> Vec<u32> {
    danh_sach::them_cham(&mocs, bay_gio, cua_so)
}

#[wasm_bindgen]
pub fn chuan_ten_viec(s: &str) -> String {
    danh_sach::chuan_ten_viec(s)
}

#[wasm_bindgen]
pub fn tao_o_thang(nam: i32, thang: i32) -> Result<JsValue, JsError> {
    ra_js(&danh_sach::tao_o_thang(nam as i64, thang as i64))
}

/// Trả [[ngày, số], ...] theo thứ tự gặp đầu tiên.
#[wasm_bindgen]
pub fn dem_theo_ngay(ngay: Vec<String>) -> Result<JsValue, JsError> {
    ra_js(&danh_sach::dem_theo_ngay(&ngay))
}

#[wasm_bindgen]
pub fn ngay_sot_gan_nhat(ngay: Vec<String>, hom_nay: &str) -> Option<String> {
    danh_sach::ngay_sot_gan_nhat(&ngay, hom_nay)
}

#[wasm_bindgen]
pub fn chon_khoang(dau: Option<String>, co_cuoi: bool, iso: Option<String>) -> u8 {
    danh_sach::chon_khoang(dau.as_deref(), co_cuoi, iso.as_deref())
}

#[wasm_bindgen]
pub fn so_ngay_khoang(a: &str, b: &str) -> f64 {
    danh_sach::so_ngay_khoang(a, b)
}

#[wasm_bindgen]
pub fn la_ngay_iso(s: &str) -> bool {
    danh_sach::la_ngay_iso(s)
}

#[wasm_bindgen]
pub fn dem_be_phong(ngay_kham: JsValue, hom_nay: &str) -> Result<Vec<u32>, JsError> {
    let ngay_kham: Vec<Option<String>> = vao(ngay_kham)?;
    let (a, b) = danh_sach::dem_be_phong(&ngay_kham, hom_nay);
    Ok(vec![a, b])
}

#[wasm_bindgen]
pub fn khoa_ten_phong(s: &str) -> String {
    danh_sach::khoa_ten_phong(s)
}

/// Trả [số thứ tự phòng đích, có đổi phòng] hoặc null.
#[wasm_bindgen]
pub fn phong_dich_chep(ds: JsValue) -> Result<JsValue, JsError> {
    let ds: Vec<danh_sach::KhoaPhong> = vao(ds)?;
    match danh_sach::phong_dich_chep(&ds) {
        Some(x) => ra_js(&x),
        None => Ok(JsValue::NULL),
    }
}

// ---------- Tổng hợp nhiều ngày (tong-hop.js) ----------

#[wasm_bindgen]
pub fn tong_hop_nhieu_ngay(dau_vao: JsValue) -> Result<JsValue, JsError> {
    let v: tong_hop::DauVao = vao(dau_vao)?;
    ra_js(&tong_hop::tong_hop(&v))
}

// ---------- Xem 2 ngày, giao tour (hai-ngay.js) ----------

#[wasm_bindgen]
pub fn chuan_ma(s: &str) -> String {
    hai_ngay::chuan_ma(s)
}

#[wasm_bindgen]
pub fn khoa_ma(s: &str) -> String {
    hai_ngay::khoa_ma(s)
}

#[wasm_bindgen]
pub fn chuan_chu(s: &str) -> String {
    hai_ngay::chuan_chu(s)
}

#[wasm_bindgen]
pub fn ten_phong_ngan(s: &str) -> String {
    hai_ngay::ten_phong_ngan(s)
}

#[wasm_bindgen]
pub fn muc_tang_giam_can(qua: JsValue, nay: JsValue) -> Result<JsValue, JsError> {
    match hai_ngay::muc_tang_giam_can(&vao(qua)?, &vao(nay)?) {
        Some(x) => ra_js(&x),
        None => Ok(JsValue::NULL),
    }
}

#[wasm_bindgen]
pub fn sap_viec_be(ds: JsValue) -> Result<Vec<u32>, JsError> {
    let ds: Vec<hai_ngay::KhoaViecBe> = vao(ds)?;
    Ok(danh_sach::sap_theo(&ds, hai_ngay::so_sanh_viec_be))
}

#[wasm_bindgen]
pub fn chu_so_ngay_sinh(raw: &str) -> String {
    hai_ngay::chu_so_ngay_sinh(raw)
}

/// Trả [[số hôm qua | -1, số hôm nay | -1], ...].
#[wasm_bindgen]
pub fn ghep_hai_ngay(q: JsValue, h: JsValue) -> Result<JsValue, JsError> {
    let q: Vec<hai_ngay::DongGhep> = vao(q)?;
    let h: Vec<hai_ngay::DongGhep> = vao(h)?;
    ra_js(&hai_ngay::ghep(&q, &h))
}

#[wasm_bindgen]
pub fn sap_the(ds: JsValue) -> Result<Vec<u32>, JsError> {
    let ds: Vec<hai_ngay::KhoaThe> = vao(ds)?;
    Ok(danh_sach::sap_theo(&ds, hai_ngay::so_sanh_the))
}

#[wasm_bindgen]
pub fn soan_giao_tour(the: JsValue, hom_qua: &str, hom_nay: &str, so_viec_con: f64, bat: Vec<u8>) -> Result<String, JsError> {
    let the: Vec<hai_ngay::TheGiao> = vao(the)?;
    let b = |i: usize| bat.get(i).is_some_and(|x| *x != 0);
    Ok(hai_ngay::soan_giao_tour(&the, hom_qua, hom_nay, so_viec_con, [b(0), b(1), b(2), b(3)]))
}

// ---------- Tab Giờ (gio.js) ----------

#[wasm_bindgen]
pub fn doc_gio(chu: &str) -> i32 {
    gio::doc_gio(chu)
}

#[wasm_bindgen]
pub fn ma_khac_hop_le(s: &str) -> String {
    gio::ma_khac_hop_le(s)
}

#[wasm_bindgen]
pub fn phut_khoang(tu: i32, den: i32, buoc: i32, moc: i32) -> Vec<i32> {
    gio::phut_khoang(&gio::Khoang { tu, den, buoc: buoc.max(1) }, moc)
}

#[wasm_bindgen]
pub fn loi_gio(gio: i32, q: i32, dong: Vec<i32>, nhom_dong: Vec<i32>, khoang: Vec<i32>, nhom_khoang: Vec<i32>, moc: i32) -> Result<JsValue, JsError> {
    ra_js(&gio::loi_gio(gio, q, &dong, &nhom_dong, &gio::doc_khoang(&khoang), &nhom_khoang, moc))
}

#[wasm_bindgen]
#[allow(clippy::too_many_arguments)]
pub fn phan_bo_gio(tu: i32, den: i32, buoc: i32, so_be: usize, dong: Vec<i32>, dong_chon: Vec<i32>, khoang: Vec<i32>, moc: i32) -> Result<JsValue, JsError> {
    ra_js(&gio::phan_bo_gio(tu, den, buoc, so_be, &dong, &dong_chon, &gio::doc_khoang(&khoang), moc))
}

#[wasm_bindgen]
pub fn gop_phut(mang: Vec<i32>, moc: i32) -> Vec<i32> {
    gio::gop_phut(&mang, moc)
}

#[wasm_bindgen]
pub fn dau_cuoi(dong: Vec<i32>, khoang: Vec<i32>, moc: i32) -> Vec<i32> {
    gio::dau_cuoi(&dong, &gio::doc_khoang(&khoang), moc)
}

#[wasm_bindgen]
pub fn khoang_trong(dong: Vec<i32>, khoang: Vec<i32>, moc: i32, toi_thieu: f64) -> Vec<i32> {
    gio::khoang_trong(&dong, &gio::doc_khoang(&khoang), moc, toi_thieu)
}

#[wasm_bindgen]
pub fn thanh_gio(dong: Vec<i32>, nhom_dong: Vec<i32>, khoang: Vec<i32>, nhom_khoang: Vec<i32>, moc: i32, du_kien: Vec<i32>) -> Result<JsValue, JsError> {
    ra_js(&gio::thanh_gio(&dong, &nhom_dong, &gio::doc_khoang(&khoang), &nhom_khoang, moc, &du_kien))
}

// ---------- Tab Khoa: quy định, quy trình (quy-dinh.js) ----------

fn vao_qd(v: JsValue) -> Result<Vec<quy_dinh::QuyDinh>, JsError> {
    vao(v)
}

#[wasm_bindgen]
pub fn qd_danh_sach(ds: JsValue, loc: &str, tim: &str, xem: Option<String>, nay: &str) -> Result<JsValue, JsError> {
    ra_js(&quy_dinh::danh_sach(&vao_qd(ds)?, loc, tim, xem.as_deref(), nay))
}

#[wasm_bindgen]
pub fn qd_nhac_hom_nay(ds: JsValue, nay: &str) -> Result<JsValue, JsError> {
    ra_js(&quy_dinh::nhac_hom_nay(&vao_qd(ds)?, nay))
}

/// Số thứ tự bản đang áp dụng ở ngày đã cho.
#[wasm_bindgen]
pub fn qd_ban_luc(q: JsValue, ngay: &str) -> Result<Option<usize>, JsError> {
    Ok(vao::<quy_dinh::QuyDinh>(q)?.ban_luc(ngay))
}

/// Câu báo lỗi, hoặc undefined nếu ngày dùng được.
#[wasm_bindgen]
pub fn qd_kiem_ngay(q: JsValue, bo_qua: Option<usize>, tu: Option<String>) -> Result<Option<String>, JsError> {
    Ok(quy_dinh::kiem_ngay(&vao(q)?, bo_qua, tu.as_deref()))
}

#[wasm_bindgen]
pub fn qd_chu_ngay(tu: Option<String>, nay: &str) -> String {
    quy_dinh::chu_ngay(tu.as_deref(), nay)
}

#[wasm_bindgen]
pub fn qd_cac_dong(nd: &str) -> Vec<String> {
    quy_dinh::cac_dong(nd).into_iter().map(String::from).collect()
}

#[wasm_bindgen]
pub fn qd_soan_chep(q: JsValue, ban: usize) -> Result<String, JsError> {
    Ok(quy_dinh::soan_chep(&vao(q)?, ban))
}

#[wasm_bindgen]
pub fn qd_tep_dang_dung(ds: JsValue) -> Result<Vec<String>, JsError> {
    Ok(quy_dinh::tep_dang_dung(&vao_qd(ds)?))
}

// ---------- Gói sao lưu tệp đính kèm (tep-dinh-kem.js) ----------

#[wasm_bindgen]
pub struct GoiTep(kho_tep::VietGoi);

#[wasm_bindgen]
impl GoiTep {
    #[wasm_bindgen(constructor)]
    pub fn new(y: i32, m: i32, d: i32, gio: i32, phut: i32) -> GoiTep {
        GoiTep(kho_tep::VietGoi::moi(y, m, d, gio, phut))
    }
    pub fn them(&mut self, ten: &str, noi_dung: &[u8]) -> Result<Vec<u8>, JsError> {
        self.0.them(ten, noi_dung).map_err(|e| JsError::new(&e))
    }
    pub fn cuoi(&self) -> Vec<u8> {
        self.0.cuoi()
    }
}

#[wasm_bindgen]
pub fn goi_tim_muc_luc(duoi: &[u8], tong: f64) -> Result<Vec<f64>, JsError> {
    kho_tep::tim_muc_luc(duoi, tong).map(Vec::from).map_err(|e| JsError::new(&e))
}

#[wasm_bindgen]
pub fn goi_doc_muc_luc(d: &[u8]) -> Result<JsValue, JsError> {
    ra_js(&kho_tep::doc_muc_luc(d).map_err(|e| JsError::new(&e))?)
}

#[wasm_bindgen]
pub fn goi_do_dai_dau(dau: &[u8]) -> Result<u32, JsError> {
    kho_tep::do_dai_dau(dau).map_err(|e| JsError::new(&e))
}

#[wasm_bindgen]
pub fn goi_crc(d: &[u8]) -> u32 {
    kho_tep::crc32(d)
}

#[wasm_bindgen]
pub fn ten_tep_sach(ten: &str) -> String {
    kho_tep::ten_sach(ten)
}
