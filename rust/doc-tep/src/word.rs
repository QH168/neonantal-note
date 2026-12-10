//! Đọc tệp Word (.docx): chữ, tiêu đề, đánh số, bảng và ảnh. Không dựng lại y hệt trang giấy.
//! Kết quả là các khối dữ liệu thuần (không phải HTML), nên không có mã lạ nào trong tệp chạy được trong app.

use quick_xml::events::{BytesStart, Event};
use quick_xml::{Reader, XmlVersion};
use serde::Serialize;
use std::collections::HashMap;
use std::io::{Cursor, Read};
use zip::ZipArchive;

const HONG: &str = "Không mở được tệp Word này, có thể tệp bị hỏng.";
/// Một phần trong tệp không được bung quá 40 MB (chống tệp cố tình làm treo máy).
const TOI_DA: u64 = 40 << 20;
const SAU_TOI_DA: usize = 120;

#[derive(Serialize, Debug, Default, PartialEq)]
pub struct Doan {
    pub chu: String,
    pub dam: bool,
    pub nghieng: bool,
    pub gach: bool,
}

#[derive(Serialize, Debug, PartialEq)]
pub struct O {
    pub khoi: Vec<Khoi>,
    pub rong: u32,
}

#[derive(Serialize, Debug, PartialEq)]
#[serde(tag = "kieu", rename_all = "camelCase")]
pub enum Khoi {
    /// cap: 0 = thường, 1–6 = tiêu đề. dau: "1.", "•"… nếu là dòng liệt kê. thut: bậc thụt vào.
    Doan { cap: u8, dau: String, thut: u8, giua: bool, doan: Vec<Doan> },
    /// so: ảnh thứ mấy, lấy bằng `TaiLieu::anh`.
    Anh { so: usize },
    Bang { hang: Vec<Vec<O>> },
}

// ---------- Cây XML nhỏ ----------

#[derive(Default, Debug)]
struct Nut {
    ten: String,
    tt: Vec<(String, String)>,
    con: Vec<Nut>,
    chu: String,
}

impl Nut {
    fn thuoc_tinh(&self, ten: &str) -> Option<&str> {
        self.tt.iter().find(|(k, _)| k == ten).map(|(_, v)| v.as_str())
    }
    fn tim(&self, ten: &str) -> Option<&Nut> {
        self.con.iter().find(|n| n.ten == ten)
    }
    fn duong(&self, ten: &[&str]) -> Option<&Nut> {
        ten.iter().try_fold(self, |n, t| n.tim(t))
    }
    /// Thuộc tính "val" của nút con.
    fn gia_tri(&self, ten: &[&str]) -> Option<&str> {
        self.duong(ten)?.thuoc_tinh("val")
    }
    /// Nút bật/tắt của Word: có mặt là bật, trừ khi ghi "0"/"false"/"none".
    fn bat(&self, ten: &str) -> bool {
        self.tim(ten).is_some_and(|n| !matches!(n.thuoc_tinh("val"), Some("0" | "false" | "none" | "off")))
    }
}

fn nut_moi(e: &BytesStart) -> Result<Nut, String> {
    let mut n = Nut { ten: e.local_name().as_ref().to_string(), ..Default::default() };
    for a in e.attributes() {
        let a = a.map_err(|_| HONG)?;
        let gt = a.normalized_value(XmlVersion::Implicit1_0).map_err(|_| HONG)?.into_owned();
        n.tt.push((a.key.local_name().as_ref().to_string(), gt));
    }
    Ok(n)
}

fn doc_xml(s: &str) -> Result<Nut, String> {
    let mut r = Reader::from_str(s.trim_start_matches('\u{FEFF}'));
    let mut chong = vec![Nut::default()];
    loop {
        match r.read_event().map_err(|_| HONG)? {
            Event::Start(e) => {
                if chong.len() > SAU_TOI_DA {
                    return Err(HONG.into());
                }
                chong.push(nut_moi(&e)?);
            }
            Event::Empty(e) => {
                let n = nut_moi(&e)?;
                chong.last_mut().ok_or(HONG)?.con.push(n);
            }
            Event::End(_) => {
                let n = chong.pop().ok_or(HONG)?;
                chong.last_mut().ok_or(HONG)?.con.push(n);
            }
            Event::Text(t) => chong.last_mut().ok_or(HONG)?.chu.push_str(&t.xml10_content()),
            Event::CData(t) => chong.last_mut().ok_or(HONG)?.chu.push_str(&t.xml10_content()),
            Event::GeneralRef(g) => {
                let c = match g.resolve_char_ref() {
                    Ok(Some(c)) => c,
                    _ => match g.xml10_content().as_ref() {
                        "amp" => '&',
                        "lt" => '<',
                        "gt" => '>',
                        "quot" => '"',
                        "apos" => '\'',
                        _ => continue,
                    },
                };
                chong.last_mut().ok_or(HONG)?.chu.push(c);
            }
            Event::Eof => break,
            _ => {}
        }
    }
    if chong.len() != 1 {
        return Err(HONG.into());
    }
    Ok(chong.remove(0))
}

// ---------- Đánh số ----------

struct Bac {
    kieu: String,
    mau: String,
    bat_dau: u32,
}

#[derive(Default)]
struct DanhSo {
    /// numId → các bậc
    bac: HashMap<String, Vec<Bac>>,
    dem: HashMap<String, Vec<u32>>,
}

impl DanhSo {
    fn doc(goc: Option<&Nut>) -> DanhSo {
        let mut kq = DanhSo::default();
        let Some(goc) = goc else { return kq };
        for num in goc.con.iter().filter(|n| n.ten == "num") {
            let (Some(id), Some(tr)) = (num.thuoc_tinh("numId"), num.gia_tri(&["abstractNumId"])) else { continue };
            let Some(a) = goc.con.iter().find(|n| n.ten == "abstractNum" && n.thuoc_tinh("abstractNumId") == Some(tr)) else { continue };
            let bac = a
                .con
                .iter()
                .filter(|n| n.ten == "lvl")
                .map(|l| Bac {
                    kieu: l.gia_tri(&["numFmt"]).unwrap_or("decimal").into(),
                    mau: l.gia_tri(&["lvlText"]).unwrap_or("").into(),
                    bat_dau: l.gia_tri(&["start"]).and_then(|s| s.parse().ok()).unwrap_or(1),
                })
                .collect();
            kq.bac.insert(id.into(), bac);
        }
        kq
    }

    fn dau(&mut self, id: &str, muc: usize) -> String {
        let Some(bac) = self.bac.get(id) else { return String::new() };
        let Some(b) = bac.get(muc) else { return String::new() };
        if b.kieu == "bullet" {
            return "•".into();
        }
        if b.kieu == "none" {
            return String::new();
        }
        let dem = self.dem.entry(id.into()).or_insert_with(|| bac.iter().map(|b| b.bat_dau.saturating_sub(1)).collect());
        dem[muc] = dem[muc].saturating_add(1);
        for k in muc + 1..dem.len() {
            dem[k] = bac[k].bat_dau.saturating_sub(1);
        }
        let mut ra = b.mau.clone();
        for k in 0..=muc.min(8) {
            let so = dem[k].max(if k < muc { bac[k].bat_dau } else { 0 });
            ra = ra.replace(&format!("%{}", k + 1), &ghi_so(so, &bac[k].kieu));
        }
        ra
    }
}

fn ghi_so(n: u32, kieu: &str) -> String {
    match kieu {
        "lowerLetter" | "upperLetter" if (1..=26).contains(&n) => {
            let c = (b'a' + (n - 1) as u8) as char;
            if kieu == "upperLetter" { c.to_ascii_uppercase().to_string() } else { c.to_string() }
        }
        "lowerRoman" | "upperRoman" if (1..=3999).contains(&n) => {
            let mut m = n;
            let mut s = String::new();
            for (v, c) in [(1000, "M"), (900, "CM"), (500, "D"), (400, "CD"), (100, "C"), (90, "XC"), (50, "L"), (40, "XL"), (10, "X"), (9, "IX"), (5, "V"), (4, "IV"), (1, "I")] {
                while m >= v {
                    s.push_str(c);
                    m -= v;
                }
            }
            if kieu == "lowerRoman" { s.to_lowercase() } else { s }
        }
        "decimalZero" => format!("{n:02}"),
        _ => n.to_string(),
    }
}

// ---------- Nội dung ----------

pub struct TaiLieu {
    pub khoi: Vec<Khoi>,
    anh: Vec<String>,
    kho: ZipArchive<Cursor<Vec<u8>>>,
}

fn doc_phan(z: &mut ZipArchive<Cursor<Vec<u8>>>, ten: &str) -> Option<Vec<u8>> {
    let f = z.by_name(ten).ok()?;
    let mut d = Vec::new();
    f.take(TOI_DA + 1).read_to_end(&mut d).ok()?;
    (d.len() as u64 <= TOI_DA).then_some(d)
}

fn doc_nut(z: &mut ZipArchive<Cursor<Vec<u8>>>, ten: &str) -> Option<Nut> {
    doc_xml(&String::from_utf8(doc_phan(z, ten)?).ok()?).ok()
}

struct May {
    so: DanhSo,
    /// mã liên kết → đường dẫn ảnh trong tệp
    lien_ket: HashMap<String, String>,
    /// mã kiểu chữ → (bậc tiêu đề, numId, bậc đánh số)
    kieu: HashMap<String, (u8, Option<String>, usize)>,
    anh: Vec<String>,
}

pub fn mo(d: Vec<u8>) -> Result<TaiLieu, String> {
    // Word có mật khẩu được gói kiểu cũ (OLE), không phải zip
    if d.starts_with(&[0xD0, 0xCF, 0x11, 0xE0]) {
        return Err("Tệp này có mật khẩu hoặc là Word đời cũ. Lưu lại dạng .docx không mật khẩu rồi thêm lại.".into());
    }
    let mut z = ZipArchive::new(Cursor::new(d)).map_err(|_| HONG)?;
    let goc = doc_nut(&mut z, "word/document.xml").ok_or(HONG)?;
    let danh_so = doc_nut(&mut z, "word/numbering.xml");
    let mut m = May { so: DanhSo::doc(danh_so.as_ref().and_then(|n| n.tim("numbering"))), lien_ket: HashMap::new(), kieu: HashMap::new(), anh: Vec::new() };
    if let Some(l) = doc_nut(&mut z, "word/_rels/document.xml.rels") {
        for r in l.tim("Relationships").map_or(&[][..], |n| &n.con) {
            if let (Some(id), Some(t)) = (r.thuoc_tinh("Id"), r.thuoc_tinh("Target"))
                && r.thuoc_tinh("TargetMode") != Some("External")
            {
                let t = t.strip_prefix('/').map_or_else(|| format!("word/{t}"), String::from);
                m.lien_ket.insert(id.into(), t);
            }
        }
    }
    if let Some(s) = doc_nut(&mut z, "word/styles.xml") {
        for k in s.tim("styles").map_or(&[][..], |n| &n.con).iter().filter(|n| n.ten == "style") {
            let Some(id) = k.thuoc_tinh("styleId") else { continue };
            let ten = k.gia_tri(&["name"]).unwrap_or("").to_lowercase();
            let cap = match ten.strip_prefix("heading ").and_then(|n| n.parse::<u8>().ok()) {
                Some(n) => n.clamp(1, 6),
                None if ten == "title" => 1,
                None => 0,
            };
            let num = k.gia_tri(&["pPr", "numPr", "numId"]).map(String::from);
            let muc = k.gia_tri(&["pPr", "numPr", "ilvl"]).and_then(|s| s.parse().ok()).unwrap_or(0);
            m.kieu.insert(id.into(), (cap, num, muc));
        }
    }
    let than = goc.duong(&["document", "body"]).ok_or(HONG)?;
    let mut khoi = Vec::new();
    m.doc_khoi(than, &mut khoi);
    Ok(TaiLieu { khoi, anh: m.anh, kho: z })
}

impl TaiLieu {
    /// Nội dung ảnh thứ `so`. Rỗng nếu không có hoặc không phải ảnh mà trình duyệt mở được.
    pub fn anh(&mut self, so: usize) -> Vec<u8> {
        let Some(t) = self.anh.get(so) else { return Vec::new() };
        doc_phan(&mut self.kho, t).unwrap_or_default()
    }
    pub fn loai_anh(&self, so: usize) -> &'static str {
        match self.anh.get(so).and_then(|t| t.rsplit('.').next()).map(str::to_lowercase).as_deref() {
            Some("png") => "image/png",
            Some("jpg" | "jpeg") => "image/jpeg",
            Some("gif") => "image/gif",
            Some("webp") => "image/webp",
            Some("bmp") => "image/bmp",
            _ => "", // EMF, WMF…: trình duyệt không mở được
        }
    }
}

impl May {
    fn doc_khoi(&mut self, n: &Nut, ra: &mut Vec<Khoi>) {
        for c in &n.con {
            match c.ten.as_str() {
                "p" => self.doc_doan(c, ra),
                "tbl" => {
                    let mut hang = Vec::new();
                    self.doc_hang(c, &mut hang);
                    if !hang.is_empty() {
                        ra.push(Khoi::Bang { hang });
                    }
                }
                "sdt" | "sdtContent" | "ins" | "smartTag" | "customXml" => self.doc_khoi(c, ra),
                _ => {}
            }
        }
    }

    fn doc_hang(&mut self, n: &Nut, ra: &mut Vec<Vec<O>>) {
        for c in &n.con {
            match c.ten.as_str() {
                "tr" => {
                    let mut hang = Vec::new();
                    self.doc_o(c, &mut hang);
                    ra.push(hang);
                }
                "sdt" | "sdtContent" | "ins" | "customXml" => self.doc_hang(c, ra),
                _ => {}
            }
        }
    }

    fn doc_o(&mut self, n: &Nut, ra: &mut Vec<O>) {
        for c in &n.con {
            match c.ten.as_str() {
                "tc" => {
                    let mut khoi = Vec::new();
                    self.doc_khoi(c, &mut khoi);
                    let rong = c.gia_tri(&["tcPr", "gridSpan"]).and_then(|s| s.parse::<u32>().ok()).unwrap_or(1).clamp(1, 60);
                    ra.push(O { khoi, rong });
                }
                "sdt" | "sdtContent" | "customXml" => self.doc_o(c, ra),
                _ => {}
            }
        }
    }

    fn doc_doan(&mut self, p: &Nut, ra: &mut Vec<Khoi>) {
        let pr = p.tim("pPr");
        let lay = |t: &[&str]| pr.and_then(|n| n.gia_tri(t));
        let (cap, num_kieu, muc_kieu) = lay(&["pStyle"]).and_then(|k| self.kieu.get(k)).cloned().unwrap_or_default();
        let num = lay(&["numPr", "numId"]).map(String::from).or(num_kieu);
        let muc = lay(&["numPr", "ilvl"]).and_then(|s| s.parse().ok()).unwrap_or(muc_kieu).min(8);
        let giua = lay(&["jc"]) == Some("center");
        let (mut doan, mut them) = (Vec::new(), Vec::new());
        self.doc_chu(p, &mut doan, &mut them);
        let co_chu = doan.iter().any(|d: &Doan| !d.chu.trim().is_empty());
        if co_chu {
            let dau = num.map_or(String::new(), |id| self.so.dau(&id, muc));
            let thut = if dau.is_empty() { 0 } else { muc as u8 };
            ra.push(Khoi::Doan { cap, dau, thut, giua, doan });
        }
        ra.append(&mut them);
    }

    /// Chữ trong một đoạn; ảnh và khung chữ nằm trong đoạn được đưa ra sau đoạn.
    fn doc_chu(&mut self, n: &Nut, doan: &mut Vec<Doan>, them: &mut Vec<Khoi>) {
        for c in &n.con {
            match c.ten.as_str() {
                "r" => {
                    let pr = c.tim("rPr");
                    let co = |t: &str| pr.is_some_and(|n| n.bat(t));
                    if co("vanish") {
                        continue;
                    }
                    let mut chu = String::new();
                    for x in &c.con {
                        match x.ten.as_str() {
                            "t" => chu.push_str(&x.chu),
                            "tab" => chu.push('\t'),
                            "br" | "cr" => chu.push('\n'),
                            "noBreakHyphen" => chu.push('\u{2011}'),
                            "sym" => chu.push('•'),
                            "drawing" | "pict" | "object" | "AlternateContent" => self.doc_hinh(x, them),
                            _ => {}
                        }
                    }
                    let d = Doan { chu, dam: co("b"), nghieng: co("i"), gach: co("u") };
                    match doan.last_mut() {
                        _ if d.chu.is_empty() => {}
                        Some(t) if (t.dam, t.nghieng, t.gach) == (d.dam, d.nghieng, d.gach) => t.chu.push_str(&d.chu),
                        _ => doan.push(d),
                    }
                }
                "del" | "moveFrom" | "pPr" => {} // chữ đã xoá khi theo dõi sửa đổi
                _ => self.doc_chu(c, doan, them),
            }
        }
    }

    fn doc_hinh(&mut self, n: &Nut, them: &mut Vec<Khoi>) {
        for c in &n.con {
            match c.ten.as_str() {
                "Fallback" => {} // bản dự phòng của cùng một hình
                "txbxContent" => self.doc_khoi(c, them),
                "blip" | "imagedata" => {
                    let id = c.thuoc_tinh("embed").or(c.thuoc_tinh("id"));
                    if let Some(t) = id.and_then(|i| self.lien_ket.get(i)) {
                        them.push(Khoi::Anh { so: self.anh.len() });
                        self.anh.push(t.clone());
                    }
                }
                _ => self.doc_hinh(c, them),
            }
        }
    }
}

#[cfg(test)]
mod kiem {
    use super::*;
    use crate::kiem_chung::goi_zip;

    fn mo_than(than: &str) -> Vec<Khoi> {
        mo_goi(than, &[]).unwrap().khoi
    }
    fn mo_goi(than: &str, them: &[(&str, &[u8])]) -> Result<TaiLieu, String> {
        let x = format!("<?xml version=\"1.0\"?><w:document xmlns:w=\"w\"><w:body>{than}</w:body></w:document>");
        let mut t: Vec<(&str, &[u8])> = vec![("word/document.xml", x.as_bytes())];
        t.extend(them);
        mo(goi_zip(&t))
    }
    fn chu(k: &Khoi) -> String {
        match k {
            Khoi::Doan { dau, doan, .. } => format!("{dau}|{}", doan.iter().map(|d| d.chu.as_str()).collect::<String>()),
            _ => "?".into(),
        }
    }

    #[test]
    fn chu_va_dinh_dang() {
        let k = mo_than("<w:p><w:r><w:t>Cân nặng &lt; 1500 &amp; tuổi &#273;ủ</w:t></w:r><w:del><w:r><w:delText>bỏ</w:delText></w:r></w:del><w:ins><w:r><w:rPr><w:b/><w:i w:val=\"0\"/></w:rPr><w:t xml:space=\"preserve\"> đậm</w:t></w:r></w:ins></w:p><w:p/>");
        let Khoi::Doan { doan, .. } = &k[0] else { panic!() };
        assert_eq!(k.len(), 1);
        assert_eq!(doan[0].chu, "Cân nặng < 1500 & tuổi đủ");
        assert_eq!((doan[1].chu.as_str(), doan[1].dam, doan[1].nghieng), (" đậm", true, false));
    }

    #[test]
    fn bang_va_o_gop() {
        let k = mo_than("<w:tbl><w:tr><w:tc><w:tcPr><w:gridSpan w:val=\"2\"/></w:tcPr><w:p><w:r><w:t>A</w:t></w:r></w:p></w:tc></w:tr><w:tr><w:tc><w:p/></w:tc><w:tc><w:p/></w:tc></w:tr></w:tbl>");
        let Khoi::Bang { hang } = &k[0] else { panic!() };
        assert_eq!((hang.len(), hang[0][0].rong, hang[1].len()), (2, 2, 2));
        assert_eq!(chu(&hang[0][0].khoi[0]), "|A");
    }

    #[test]
    fn danh_so_tieu_de() {
        let num = r#"<w:numbering xmlns:w="w"><w:abstractNum w:abstractNumId="0"><w:lvl><w:start w:val="1"/><w:numFmt w:val="decimal"/><w:lvlText w:val="%1."/></w:lvl><w:lvl><w:numFmt w:val="lowerLetter"/><w:lvlText w:val="%1.%2)"/></w:lvl></w:abstractNum><w:abstractNum w:abstractNumId="1"><w:lvl><w:numFmt w:val="bullet"/><w:lvlText w:val="x"/></w:lvl></w:abstractNum><w:num w:numId="5"><w:abstractNumId w:val="0"/></w:num><w:num w:numId="6"><w:abstractNumId w:val="1"/></w:num></w:numbering>"#;
        let st = r#"<w:styles xmlns:w="w"><w:style w:styleId="Tde"><w:name w:val="heading 2"/></w:style></w:styles>"#;
        let d = |id: &str, m: &str| format!("<w:p><w:pPr><w:numPr><w:ilvl w:val=\"{m}\"/><w:numId w:val=\"{id}\"/></w:numPr></w:pPr><w:r><w:t>x</w:t></w:r></w:p>");
        let than = d("5", "0") + &d("5", "1") + &d("5", "1") + &d("5", "0") + &d("5", "1") + &d("6", "0") + &d("9", "0") + &d("5", "8")
            + "<w:p><w:pPr><w:pStyle w:val=\"Tde\"/></w:pPr><w:r><w:t>T</w:t></w:r></w:p>";
        let t = mo_goi(&than, &[("word/numbering.xml", num.as_bytes()), ("word/styles.xml", st.as_bytes())]).unwrap();
        assert_eq!(t.khoi.iter().map(chu).collect::<Vec<_>>(), ["1.|x", "1.a)|x", "1.b)|x", "2.|x", "2.a)|x", "•|x", "|x", "|x", "|T"]);
        assert!(matches!(t.khoi[8], Khoi::Doan { cap: 2, .. }));
    }

    #[test]
    fn anh_trong_tep() {
        let rel = r#"<Relationships><Relationship Id="r1" Target="media/a.png"/><Relationship Id="r2" Target="http://x" TargetMode="External"/></Relationships>"#;
        let h = |id: &str| format!("<w:p><w:r><w:drawing><a:blip r:embed=\"{id}\"/></w:drawing></w:r></w:p>");
        let mut t = mo_goi(&(h("r1") + &h("r2")), &[("word/_rels/document.xml.rels", rel.as_bytes()), ("word/media/a.png", b"anh")]).unwrap();
        assert_eq!(t.khoi, [Khoi::Anh { so: 0 }]); // ảnh trên mạng không được tải
        assert_eq!((t.anh(0), t.loai_anh(0)), (b"anh".to_vec(), "image/png"));
        assert!(t.anh(7).is_empty());
    }

    #[test]
    fn tep_hong_thi_bao_loi() {
        assert!(mo(b"x".to_vec()).is_err());
        assert!(mo(goi_zip(&[("a.txt", b"x")])).is_err());
        assert!(mo(goi_zip(&[("word/document.xml", b"<w:document><w:body>")])).is_err());
        assert!(mo(vec![0xD0, 0xCF, 0x11, 0xE0, 0]).err().unwrap().contains("mật khẩu"));
        let sau = "<a>".repeat(5000) + &"</a>".repeat(5000);
        assert!(mo(goi_zip(&[("word/document.xml", sau.as_bytes())])).is_err()); // lồng quá sâu: không được sập
    }
}
