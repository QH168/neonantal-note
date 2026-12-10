//! Mở tệp Word, Excel đính kèm ở tab Khoa (bác sĩ duyệt thư viện 10/12/2026).
//! Gói wasm riêng (doc_tep_bg.wasm): chỉ nạp khi bác sĩ mở tệp, để app mở nhanh như cũ. Không gửi gì ra mạng.

pub mod excel;
pub mod word;

use serde::Serialize;
use wasm_bindgen::prelude::*;

fn ra_js<T: Serialize>(v: &T) -> Result<JsValue, JsError> {
    v.serialize(&serde_wasm_bindgen::Serializer::json_compatible())
        .map_err(|e| JsError::new(&e.to_string()))
}

#[wasm_bindgen]
pub struct TepWord(word::TaiLieu);

#[wasm_bindgen]
impl TepWord {
    #[wasm_bindgen(constructor)]
    pub fn new(d: Vec<u8>) -> Result<TepWord, JsError> {
        word::mo(d).map(TepWord).map_err(|e| JsError::new(&e))
    }
    pub fn khoi(&self) -> Result<JsValue, JsError> {
        ra_js(&self.0.khoi)
    }
    pub fn anh(&mut self, so: usize) -> Vec<u8> {
        self.0.anh(so)
    }
    pub fn loai_anh(&self, so: usize) -> String {
        self.0.loai_anh(so).into()
    }
}

#[wasm_bindgen]
pub fn doc_excel(d: Vec<u8>) -> Result<JsValue, JsError> {
    ra_js(&excel::mo(d).map_err(|e| JsError::new(&e))?)
}

#[wasm_bindgen]
pub fn doc_csv(s: &str) -> Result<JsValue, JsError> {
    ra_js(&[excel::doc_csv(s)])
}

#[cfg(test)]
pub mod kiem_chung {
    use std::io::{Cursor, Write};
    use zip::write::SimpleFileOptions;

    pub fn goi_zip(tep: &[(&str, &[u8])]) -> Vec<u8> {
        let mut z = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for (t, d) in tep {
            z.start_file(*t, SimpleFileOptions::default()).unwrap();
            z.write_all(d).unwrap();
        }
        z.finish().unwrap().into_inner()
    }
}
