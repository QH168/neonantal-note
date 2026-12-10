//! Gói sao lưu ảnh và tệp đính kèm, tách riêng với bản sao lưu hằng ngày (bác sĩ chọn 10/12/2026).
//! Gói là tệp .zip không nén: ảnh và PDF vốn đã nén sẵn, và bác sĩ mở được bằng Windows mà không cần app.
//! Rust chỉ viết phần đầu, phần mục lục và kiểm lỗi; nội dung tệp do trình duyệt ghép vào,
//! nên mỗi lúc chỉ có một tệp trong bộ nhớ (iPhone không bị quá tải). Không cần thư viện ngoài.

use serde::Serialize;

const DAU_TEP: u32 = 0x0403_4b50;
const DAU_MUC: u32 = 0x0201_4b50;
const DAU_CUOI: u32 = 0x0605_4b50;
/// Tên tệp ghi bằng UTF-8, để tên tiếng Việt không hỏng.
const CO_UTF8: u16 = 0x0800;

const fn bang_crc() -> [u32; 256] {
    let mut bang = [0u32; 256];
    let mut i = 0;
    while i < 256 {
        let mut c = i as u32;
        let mut k = 0;
        while k < 8 {
            c = if c & 1 == 1 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
            k += 1;
        }
        bang[i] = c;
        i += 1;
    }
    bang
}
static BANG: [u32; 256] = bang_crc();

/// Mã kiểm CRC-32: tệp sai một byte là phát hiện được.
pub fn crc32(d: &[u8]) -> u32 {
    !d.iter().fold(!0u32, |c, b| BANG[((c ^ *b as u32) & 0xFF) as usize] ^ (c >> 8))
}

/// Bỏ các ký tự Windows không cho đặt tên tệp; giữ dấu tiếng Việt; dài tối đa 80 ký tự, giữ đuôi tệp.
pub fn ten_sach(ten: &str) -> String {
    let s: String = ten
        .chars()
        .map(|c| if c.is_control() || "<>:\"/\\|?*".contains(c) { '-' } else { c })
        .collect();
    let s = s.trim_matches(|c: char| c == '.' || c.is_whitespace());
    if s.is_empty() {
        return "tep".into();
    }
    if s.chars().count() <= 80 {
        return s.into();
    }
    let duoi: String = match s.rsplit_once('.') {
        Some((_, d)) if d.chars().count() <= 8 => format!(".{d}"),
        _ => String::new(),
    };
    s.chars().take(80 - duoi.chars().count()).collect::<String>() + &duoi
}

struct Muc {
    ten: String,
    crc: u32,
    dai: u32,
    vi_tri: u32,
}

/// Người viết gói: gọi `them` cho từng tệp, rồi `cuoi`.
pub struct VietGoi {
    muc: Vec<Muc>,
    vi_tri: u64,
    gio: u16,
    ngay: u16,
}

impl VietGoi {
    pub fn moi(y: i32, m: i32, d: i32, gio: i32, phut: i32) -> VietGoi {
        let nam = (y - 1980).clamp(0, 127) as u16;
        VietGoi {
            muc: Vec::new(),
            vi_tri: 0,
            gio: ((gio.clamp(0, 23) as u16) << 11) | ((phut.clamp(0, 59) as u16) << 5),
            ngay: (nam << 9) | ((m.clamp(1, 12) as u16) << 5) | d.clamp(1, 31) as u16,
        }
    }

    fn phan_chung(&self, ra: &mut Vec<u8>, m: &Muc) {
        ra.extend(20u16.to_le_bytes());
        ra.extend(CO_UTF8.to_le_bytes());
        ra.extend(0u16.to_le_bytes()); // không nén
        ra.extend(self.gio.to_le_bytes());
        ra.extend(self.ngay.to_le_bytes());
        ra.extend(m.crc.to_le_bytes());
        ra.extend(m.dai.to_le_bytes());
        ra.extend(m.dai.to_le_bytes());
        ra.extend((m.ten.len() as u16).to_le_bytes());
        ra.extend(0u16.to_le_bytes());
    }

    /// Trả phần đầu của một tệp; trình duyệt ghép ngay nội dung tệp vào sau.
    pub fn them(&mut self, ten: &str, noi_dung: &[u8]) -> Result<Vec<u8>, String> {
        let sau = self.vi_tri + 30 + ten.len() as u64 + noi_dung.len() as u64;
        if self.muc.len() >= 60_000 || ten.len() > 1000 || sau > 2_000_000_000 {
            return Err("Quá nhiều hoặc quá nặng cho một gói sao lưu. Chia thành nhiều lần.".into());
        }
        let m = Muc { ten: ten.into(), crc: crc32(noi_dung), dai: noi_dung.len() as u32, vi_tri: self.vi_tri as u32 };
        let mut ra = Vec::with_capacity(30 + ten.len());
        ra.extend(DAU_TEP.to_le_bytes());
        self.phan_chung(&mut ra, &m);
        ra.extend(ten.as_bytes());
        self.vi_tri = sau;
        self.muc.push(m);
        Ok(ra)
    }

    /// Mục lục ở cuối gói.
    pub fn cuoi(&self) -> Vec<u8> {
        let mut ra = Vec::new();
        for m in &self.muc {
            ra.extend(DAU_MUC.to_le_bytes());
            ra.extend(20u16.to_le_bytes());
            self.phan_chung(&mut ra, m);
            ra.extend([0u8; 10]); // ghi chú, số đĩa, thuộc tính
            ra.extend(m.vi_tri.to_le_bytes());
            ra.extend(m.ten.as_bytes());
        }
        let dai = ra.len() as u32;
        let so = (self.muc.len() as u16).to_le_bytes();
        ra.extend(DAU_CUOI.to_le_bytes());
        ra.extend([0u8; 4]);
        ra.extend(so);
        ra.extend(so);
        ra.extend(dai.to_le_bytes());
        ra.extend((self.vi_tri as u32).to_le_bytes());
        ra.extend(0u16.to_le_bytes());
        ra
    }
}

// ---------- Đọc gói ----------

const HONG: &str = "Gói tệp đính kèm bị hỏng hoặc tải chưa xong. Lấy lại gói từ OneDrive.";

fn u16_tai(d: &[u8], i: usize) -> Result<u16, String> {
    d.get(i..i + 2).map(|b| u16::from_le_bytes([b[0], b[1]])).ok_or(HONG.into())
}
fn u32_tai(d: &[u8], i: usize) -> Result<u32, String> {
    d.get(i..i + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]])).ok_or(HONG.into())
}

/// `duoi`: tối đa 65 557 byte cuối của gói; `tong`: độ dài cả gói. Trả [vị trí, độ dài] của mục lục.
pub fn tim_muc_luc(duoi: &[u8], tong: f64) -> Result<[f64; 2], String> {
    let dau = (0..duoi.len().saturating_sub(21))
        .rev()
        .find(|&i| u32_tai(duoi, i) == Ok(DAU_CUOI) && u16_tai(duoi, i + 20).is_ok_and(|c| i + 22 + c as usize == duoi.len()))
        .ok_or("Tệp này không phải gói ảnh và tệp đính kèm của app.")?;
    let dai = u32_tai(duoi, dau + 12)? as f64;
    let vi_tri = u32_tai(duoi, dau + 16)? as f64;
    if vi_tri + dai > tong - (duoi.len() - dau) as f64 {
        return Err(HONG.into());
    }
    Ok([vi_tri, dai])
}

#[derive(Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MucDoc {
    pub ten: String,
    pub crc: u32,
    pub dai: u32,
    pub vi_tri: u32,
}

/// Đọc mục lục. Gói đã bị nén lại bằng phần mềm khác thì báo rõ, không đọc sai.
pub fn doc_muc_luc(d: &[u8]) -> Result<Vec<MucDoc>, String> {
    let (mut i, mut ra) = (0usize, Vec::new());
    while i < d.len() {
        if u32_tai(d, i)? != DAU_MUC {
            return Err(HONG.into());
        }
        let (co, kieu) = (u16_tai(d, i + 8)?, u16_tai(d, i + 10)?);
        if kieu != 0 || co & 1 == 1 {
            return Err("Gói này đã bị nén lại bằng phần mềm khác. Dùng đúng gói do app tạo ra.".into());
        }
        let (crc, nen, dai) = (u32_tai(d, i + 16)?, u32_tai(d, i + 20)?, u32_tai(d, i + 24)?);
        let (n, x, c) = (u16_tai(d, i + 28)? as usize, u16_tai(d, i + 30)? as usize, u16_tai(d, i + 32)? as usize);
        let vi_tri = u32_tai(d, i + 42)?;
        let ten = d.get(i + 46..i + 46 + n).ok_or(HONG)?;
        if nen != dai || i + 46 + n + x + c > d.len() {
            return Err(HONG.into());
        }
        let ten = std::str::from_utf8(ten).map_err(|_| HONG)?.to_string();
        ra.push(MucDoc { ten, crc, dai, vi_tri });
        i += 46 + n + x + c;
    }
    Ok(ra)
}

/// `dau`: 30 byte đầu của một tệp trong gói. Trả số byte phải bỏ qua để tới nội dung.
pub fn do_dai_dau(dau: &[u8]) -> Result<u32, String> {
    if u32_tai(dau, 0)? != DAU_TEP {
        return Err(HONG.into());
    }
    Ok(30 + u16_tai(dau, 26)? as u32 + u16_tai(dau, 28)? as u32)
}

#[cfg(test)]
mod kiem {
    use super::*;

    fn goi(tep: &[(&str, &[u8])]) -> Vec<u8> {
        let mut v = VietGoi::moi(2026, 12, 10, 23, 5);
        let mut ra = Vec::new();
        for (t, d) in tep {
            ra.extend(v.them(t, d).unwrap());
            ra.extend(*d);
        }
        ra.extend(v.cuoi());
        ra
    }
    fn mo(g: &[u8]) -> Result<Vec<(String, Vec<u8>)>, String> {
        let [a, n] = tim_muc_luc(&g[g.len().saturating_sub(65_557)..], g.len() as f64)?;
        doc_muc_luc(&g[a as usize..(a + n) as usize])?
            .into_iter()
            .map(|m| {
                let a = m.vi_tri as usize;
                let b = a + do_dai_dau(&g[a..a + 30])? as usize;
                let d = g[b..b + m.dai as usize].to_vec();
                if crc32(&d) != m.crc { Err(HONG.into()) } else { Ok((m.ten, d)) }
            })
            .collect()
    }

    #[test]
    fn crc_chuan() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        assert_eq!(crc32(b""), 0);
    }

    #[test]
    fn dong_roi_mo_lai_giong_het() {
        let tep: [(&str, &[u8]); 3] = [("tep/Giờ thăm bé.jpg", &[0xFF, 0, 1, 2]), ("rong.txt", &[]), ("x.pdf", b"PK\x05\x06gia")];
        let r = mo(&goi(&tep)).unwrap();
        assert_eq!(r.len(), 3);
        for ((t, d), (t2, d2)) in tep.iter().zip(&r) {
            assert_eq!((*t, *d), (t2.as_str(), d2.as_slice()));
        }
        assert!(mo(&goi(&[])).unwrap().is_empty());
    }

    #[test]
    fn goi_hong_thi_bao_loi() {
        let g = goi(&[("a.jpg", b"noi dung anh")]);
        assert!(mo(&g[..g.len() - 1]).is_err()); // tải thiếu
        assert!(mo(b"khong phai goi").is_err());
        assert!(mo(b"").is_err());
        let mut h = g.clone();
        h[36] ^= 1; // sai một byte trong ảnh
        assert!(mo(&h).is_err());
        // sửa bừa từng byte: được báo lỗi, không được sập
        for i in 0..g.len() {
            let mut h = g.clone();
            h[i] = h[i].wrapping_add(1);
            let Ok([a, n]) = tim_muc_luc(&h, h.len() as f64) else { continue };
            let _ = doc_muc_luc(&h[a as usize..(a + n) as usize]);
        }
    }

    #[test]
    fn ten_tep_sach() {
        assert_eq!(ten_sach("a/b:c?.pdf"), "a-b-c-.pdf");
        assert_eq!(ten_sach("../..\\x"), "-..-x");
        assert_eq!(ten_sach("  . "), "tep");
        let t = ten_sach(&("ă".repeat(200) + ".jpeg"));
        assert!(t.chars().count() == 80 && t.ends_with(".jpeg"));
    }
}
