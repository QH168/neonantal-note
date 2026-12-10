//! Đọc tệp Excel (.xlsx, .xls) và .csv thành bảng chữ. Chỉ đọc kết quả đã tính sẵn trong tệp, không chạy công thức hay macro.

use calamine::{Data, Reader, SheetVisible, open_workbook_auto_from_rs};
use serde::Serialize;
use std::io::Cursor;

pub const DONG_TOI_DA: usize = 500;
pub const COT_TOI_DA: usize = 60;

#[derive(Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Trang {
    pub ten: String,
    pub hang: Vec<Vec<String>>,
    /// Tổng số dòng trong tệp (có thể nhiều hơn số dòng trả về).
    pub tong_dong: usize,
}

fn ghi_so(f: f64) -> String {
    if f == f.trunc() && f.abs() < 1e15 {
        return format!("{}", f as i64);
    }
    // 15 chữ số có nghĩa như Excel: 0.1 + 0.2 hiện 0,3 chứ không phải 0,30000000000000004
    let f: f64 = format!("{f:.14e}").parse().unwrap_or(f);
    f.to_string().replace('.', ",")
}

fn ghi_o(o: &Data) -> String {
    match o {
        Data::Empty => String::new(),
        Data::String(s) => s.clone(),
        Data::Int(n) => n.to_string(),
        Data::Float(f) => ghi_so(*f),
        Data::Bool(b) => (if *b { "Đúng" } else { "Sai" }).into(),
        Data::DateTimeIso(s) | Data::DurationIso(s) => s.clone(),
        Data::Error(e) => e.to_string(),
        Data::DateTime(t) => {
            let v = t.as_f64();
            if t.is_duration() {
                let phut = (v * 1440.0).round() as i64;
                return format!("{}:{:02}", phut / 60, phut % 60);
            }
            let (y, m, d, g, p, ..) = t.to_ymd_hms_milli();
            if v.abs() < 1.0 {
                return format!("{g:02}:{p:02}");
            }
            let ngay = format!("{d:02}/{m:02}/{y}");
            if v == v.trunc() { ngay } else { format!("{ngay} {g:02}:{p:02}") }
        }
    }
}

/// Bỏ ô trống thừa ở cuối dòng và dòng trống thừa ở cuối bảng.
fn gon(mut hang: Vec<Vec<String>>) -> Vec<Vec<String>> {
    for h in &mut hang {
        while h.last().is_some_and(String::is_empty) {
            h.pop();
        }
    }
    while hang.last().is_some_and(Vec::is_empty) {
        hang.pop();
    }
    hang
}

pub fn mo(d: Vec<u8>) -> Result<Vec<Trang>, String> {
    let mut w = open_workbook_auto_from_rs(Cursor::new(d))
        .map_err(|_| "Không mở được tệp Excel này. Tệp có thể bị hỏng hoặc có mật khẩu.")?;
    let ten: Vec<String> = w.sheets_metadata().iter().filter(|s| s.visible == SheetVisible::Visible).map(|s| s.name.clone()).collect();
    Ok(ten
        .into_iter()
        .filter_map(|ten| {
            let r = w.worksheet_range(&ten).ok()?;
            let hang = r.rows().take(DONG_TOI_DA).map(|h| h.iter().take(COT_TOI_DA).map(ghi_o).collect()).collect();
            Some(Trang { ten, hang: gon(hang), tong_dong: r.height() })
        })
        .collect())
}

/// CSV: tự nhận dấu ngăn cách (phẩy, chấm phẩy, tab) theo dòng đầu.
pub fn doc_csv(s: &str) -> Trang {
    let s = s.trim_start_matches('\u{FEFF}');
    let dau = s.lines().next().unwrap_or("");
    let ngan = [',', ';', '\t'].into_iter().rev().max_by_key(|c| dau.matches(*c).count()).unwrap_or(',');
    let (mut hang, mut dong, mut o, mut trong_ngoac, mut tong) = (Vec::new(), Vec::new(), String::new(), false, 0usize);
    let mut it = s.chars().peekable();
    let mut het_dong = |dong: &mut Vec<String>, o: &mut String| {
        dong.push(std::mem::take(o));
        dong.truncate(COT_TOI_DA);
        let d = std::mem::take(dong);
        tong += 1;
        if hang.len() < DONG_TOI_DA {
            hang.push(d);
        }
    };
    while let Some(c) = it.next() {
        match c {
            '"' if trong_ngoac && it.peek() == Some(&'"') => {
                o.push('"');
                it.next();
            }
            '"' if trong_ngoac || o.is_empty() => trong_ngoac = !trong_ngoac,
            c if c == ngan && !trong_ngoac => dong.push(std::mem::take(&mut o)),
            '\r' if !trong_ngoac => {}
            '\n' if !trong_ngoac => het_dong(&mut dong, &mut o),
            c => o.push(c),
        }
    }
    if !o.is_empty() || !dong.is_empty() {
        het_dong(&mut dong, &mut o);
    }
    Trang { ten: String::new(), hang: gon(hang), tong_dong: tong }
}

#[cfg(test)]
mod kiem {
    use super::*;
    use crate::kiem_chung::goi_zip;

    #[test]
    fn xlsx_chu_so_ngay_trang_an() {
        let d = goi_zip(&[
            ("[Content_Types].xml", br#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"/>"#),
            ("_rels/.rels", br#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="r1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/></Relationships>"#),
            ("xl/workbook.xml", r#"<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="Lịch trực" sheetId="1" r:id="r1"/><sheet name="Ẩn" sheetId="2" state="hidden" r:id="r2"/></sheets></workbook>"#.as_bytes()),
            ("xl/_rels/workbook.xml.rels", br#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="r1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/><Relationship Id="r2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/><Relationship Id="r3" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/></Relationships>"#),
            ("xl/styles.xml", br#"<styleSheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><cellXfs><xf numFmtId="0"/><xf numFmtId="14"/></cellXfs></styleSheet>"#),
            ("xl/worksheets/sheet1.xml", r#"<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><dimension ref="A1:D2"/><sheetData><row r="1"><c r="A1" t="inlineStr"><is><t>Cân nặng &lt; 1500</t></is></c><c r="B1"><v>1850</v></c><c r="C1"><v>0.30000000000000004</v></c><c r="D1" s="1"><v>46366</v></c></row><row r="2"><c r="B2" t="b"><v>1</v></c></row></sheetData></worksheet>"#.as_bytes()),
        ]);
        let t = mo(d).unwrap();
        assert_eq!(t.len(), 1, "trang ẩn không hiện");
        assert_eq!(t[0].ten, "Lịch trực");
        assert_eq!(t[0].hang[0], ["Cân nặng < 1500", "1850", "0,3", "10/12/2026"]);
        assert_eq!(t[0].hang[1], ["", "Đúng"]);
    }

    #[test]
    fn excel_hong() {
        assert!(mo(b"x".to_vec()).is_err());
        assert!(mo(Vec::new()).is_err());
    }

    #[test]
    fn csv() {
        let t = doc_csv("\u{FEFF}Ca;Giờ\r\n\"Sáng; 1\";\"a \"\"b\"\"\"\n\n");
        assert_eq!(t.hang, [vec!["Ca", "Giờ"], vec!["Sáng; 1", "a \"b\""]]);
        assert_eq!(doc_csv("a,b").hang, [["a", "b"]]);
        assert!(doc_csv("").hang.is_empty());
        let nhieu = doc_csv(&"x,y\n".repeat(800));
        assert_eq!((nhieu.hang.len(), nhieu.tong_dong), (500, 800));
    }
}
