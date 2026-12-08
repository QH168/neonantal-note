// Luật thuần cho tab Giờ (giờ nhập máy / giờ khám của bé, khoảng giờ người khác dùng, chia giờ nhanh).
// Không import db/React, không dùng window, không đọc đồng hồ: nhận mốc ngày làm việc qua tham số `moc`.
// Giờ lưu là số nguyên phút 0–1439 tính từ 00:00, hoặc null (chưa có giờ).
import { MOC_MAC_DINH, chuanHoaMoc } from './cai-dat.js';
import rs from './rust.js';
// Từ 08/12/2026 (giai đoạn 1): đọc giờ gõ vào, mã giường khác, giờ trùng, chia giờ nhanh, gộp phút, chỗ trống và thanh giờ
// do Rust làm (rust/src/gio.rs). Ở đây giữ các phép kiểm một dòng, chữ hiện ra màn hình và lắp kết quả về đúng dòng gốc.

const NGAY = 1440;

// Mốc lạ → chuanHoaMoc (mốc 0 hợp lệ); thiếu → 420.
const mocDung = (moc) => (moc === undefined || moc === null ? MOC_MAC_DINH : chuanHoaMoc(moc));

// Có giờ hợp lệ không: số nguyên 0..1439.
export const coGio = (t) => Number.isInteger(t) && t >= 0 && t < NGAY;

// Chữ → phút. Rỗng → null; sai → NaN.
// Nhận: '815', '0815', '8:15', '08h15', '8H15', '08.15' → 495; '8', '08', '8h' → 480.
export function docGio(chu) {
  if (chu === null || chu === undefined) return null;
  const v = rs.doc_gio(String(chu));
  return v === -2 ? null : v === -1 ? NaN : v;
}

// 495 → '08h15'; không phải giờ hợp lệ → ''.
export const chuGio = (t) => (coGio(t) ? String(Math.floor(t / 60)).padStart(2, '0') + 'h' + String(t % 60).padStart(2, '0') : '');

// Thứ tự trong ngày làm việc: giờ trước mốc xếp cuối ngày (cộng 1440).
export const thuTu = (t, moc) => {
  const m = mocDung(moc);
  return t < m ? t + NGAY : t;
};

// Khoảng hợp lệ: cả hai đầu là giờ, đầu sau không trước đầu trước (theo thứ tự ngày làm việc).
export const khoangHopLe = (k, moc) => !!k && coGio(k.tu) && coGio(k.den) && thuTu(k.den, moc) >= thuTu(k.tu, moc);

// Bước nhảy của khoảng (bác sĩ duyệt 26/11/2026): trường thường `buoc` 2–60 = người khác chỉ dùng tu, tu+buoc, tu+2·buoc… đến den;
// không có / 1 / giá trị lạ = liền (mọi phút trong khoảng), nên khoảng lưu trước đây vẫn hiểu như cũ.
export const buocKhoang = (k) => (k && Number.isInteger(k.buoc) && k.buoc >= 2 && k.buoc <= 60 ? k.buoc : 1);
// Bước gõ vào hợp lệ: bỏ trống (null/undefined) hoặc số nguyên 1–60.
export const buocHopLe = (b) => b === null || b === undefined || (Number.isInteger(b) && b >= 1 && b <= 60);

// Giờ t nằm trong khoảng k (tính cả hai đầu, theo bước). Khoảng không hợp lệ → false.
export const trongKhoang = (t, k, moc) => {
  if (!coGio(t) || !khoangHopLe(k, moc)) return false;
  const x = thuTu(t, moc);
  const a = thuTu(k.tu, moc);
  return x >= a && x <= thuTu(k.den, moc) && (x - a) % buocKhoang(k) === 0;
};

// Các phút đã dùng của khoảng (giờ đồng hồ, theo thứ tự ngày làm việc). Khoảng không hợp lệ → [].
export function phutKhoang(k, moc) {
  const m = mocDung(moc);
  if (!khoangHopLe(k, m)) return [];
  return Array.from(rs.phut_khoang(k.tu, k.den, buocKhoang(k), m));
}

// Giờ cuối chốt về phút cuối đúng bước (09h00–09h32 cách 5 → 09h30). Khoảng không hợp lệ → den giữ nguyên.
export function denDungBuoc(k, moc) {
  const p = phutKhoang(k, moc);
  return p.length ? p[p.length - 1] : k?.den;
}

// Dữ liệu đưa sang Rust: giờ từng dòng (-1 = không có giờ), khoảng phẳng [tu, den, buoc, …] (-1 = không hợp lệ),
// và nhóm id (hai dòng cùng id thì cùng số; id thiếu hoặc NaN = -1, không bằng id nào, như phép !== cũ).
const gioDong = (d) => (d && coGio(d.gio) ? d.gio : -1);
const dsGioDong = (dong) => Array.from(dong || [], gioDong);
const phangKhoang = (khoang) => Array.from(khoang || [], (k) => (k && coGio(k.tu) && coGio(k.den) ? [k.tu, k.den, buocKhoang(k)] : [-1, -1, 1])).flat();
function taoNhom() {
  const so = new Map();
  return (id) => {
    if (id === undefined || id === null || Number.isNaN(id)) return -1;
    if (!so.has(id)) so.set(id, so.size);
    return so.get(id);
  };
}
const nhomCua = (ds, nhom) => Array.from(ds || [], (a) => (a ? nhom(a.id) : -1));

// Các chỗ giờ của một bé trùng: với bé khác (kieu 'be') và với khoảng người khác dùng (kieu 'khoang').
// dong = [{ id, ma, gio }], khoang = [{ id, tu, den, bs }]. Bỏ qua chính nó (cùng id) và dòng không có giờ.
export function loiGio({ id, gio } = {}, dong = [], khoang = [], moc) {
  if (!coGio(gio)) return [];
  const nhom = taoNhom();
  const ds = Array.from(dong || []);
  const ks = Array.from(khoang || []);
  const r = rs.loi_gio(gio, nhom(id), dsGioDong(ds), nhomCua(ds, nhom), phangKhoang(ks), nhomCua(ks, nhom), mocDung(moc));
  return [
    ...r.be.map((i) => ({ kieu: 'be', id: ds[i].id, ma: ds[i].ma, gio: ds[i].gio })),
    ...r.khoang.map((i) => ({ kieu: 'khoang', id: ks[i].id, tu: ks[i].tu, den: ks[i].den, buoc: buocKhoang(ks[i]), bs: ks[i].bs })),
  ];
}

// Chia giờ nhanh. chon = id bé theo thứ tự chia; den null = đến hết ngày làm việc; buoc 1..60 (sai → 1).
// Mỗi bé lấy phút trống sớm nhất từ con trỏ, rồi con trỏ += buoc. Phút bận: trong khoảng, hoặc giờ của dòng có id KHÔNG nằm trong chon.
// Bé không được giờ (thieu) mà đang có giờ cũ thì giờ cũ vẫn còn → coi là bận và tính lại cho tới khi ổn định.
// Trả { hopLe, gio: Map id → phút, thieu: [id], bo: [phút bận đã nhảy qua], dau, cuoi }.
export function phanBoGio({ tu, den, buoc, chon } = {}, dong = [], khoang = [], moc) {
  const m = mocDung(moc);
  const ids = [...new Set(Array.isArray(chon) ? chon : [])];
  const viTri = new Map(ids.map((id, i) => [id, i]));
  const ds = Array.from(dong || []);
  const r = rs.phan_bo_gio(
    coGio(tu) ? tu : -1,
    den === null || den === undefined ? -2 : coGio(den) ? den : -1,
    Number.isInteger(buoc) && buoc >= 1 && buoc <= 60 ? buoc : 1,
    ids.length,
    dsGioDong(ds),
    ds.map((d) => (d && viTri.has(d.id) ? viTri.get(d.id) : -1)),
    phangKhoang(khoang),
    m,
  );
  if (!r.hopLe) return { hopLe: false, gio: new Map(), thieu: ids, bo: [], dau: null, cuoi: null };
  const gio = new Map();
  const thieu = [];
  ids.forEach((id, i) => (r.gio[i] >= 0 ? gio.set(id, r.gio[i]) : thieu.push(id)));
  return { hopLe: true, gio, thieu, bo: r.bo, dau: r.dau < 0 ? null : r.dau, cuoi: r.cuoi < 0 ? null : r.cuoi };
}

const thanhDoan = (phang) => {
  const kq = [];
  for (let i = 0; i < phang.length; i += 2) kq.push({ tu: phang[i], den: phang[i + 1] });
  return kq;
};

// Gộp các phút liền nhau (theo thứ tự ngày làm việc) thành đoạn [{ tu, den }].
export function gopPhut(mang, moc) {
  return thanhDoan(rs.gop_phut((mang || []).filter(coGio), mocDung(moc)));
}

// Giờ đầu và giờ cuối (cho thanh giờ). Không có gì → null.
export function dauCuoi(dong, khoang, moc) {
  const r = rs.dau_cuoi(dsGioDong(dong), phangKhoang(khoang), mocDung(moc));
  return r.length ? { dau: r[0], cuoi: r[1] } : null;
}

// Các đoạn trống nằm GIỮA các giờ/khoảng đã có, dài ít nhất toiThieu phút (đếm phút trống).
export function khoangTrong(dong, khoang, moc, toiThieu = 5) {
  return thanhDoan(rs.khoang_trong(dsGioDong(dong), phangKhoang(khoang), mocDung(moc), Number(toiThieu)));
}

// Mã giường ngoài tab Khám: bỏ khoảng trắng đầu/cuối, viết hoa, chỉ chữ không dấu, số, dấu gạch nối, 1–8 ký tự. Sai → ''.
export function maKhacHopLe(s) {
  return typeof s === 'string' ? rs.ma_khac_hop_le(s) : '';
}

// Ô "Bác Sĩ": gộp khoảng trắng, cắt 20 ký tự. Không phải chuỗi → ''.
export function chuanBacSi(s) {
  if (typeof s !== 'string') return '';
  return s.trim().replace(/\s+/g, ' ').slice(0, 20);
}

// ---------- Cho màn hình tab Giờ (đợt 2) ----------

/**
 * Phần tính của thanh giờ (hàm thuần; vị trí là % chiều rộng thanh, 0–100).
 * Thanh chạy từ giờ đầu đến hết PHÚT của giờ cuối (tong = cuoi + 1 − dau) nên hai mép khít.
 * dong = [{ id, ma, gio }], khoang = [{ id, tu, den, bs }], duKien = Map hoặc object id → phút (giờ đang xem trước, không bắt buộc).
 * Trả { coGio:false } khi chưa có giờ nào; ngược lại
 *  { coGio:true, dau, cuoi (giờ đồng hồ), tong (phút),
 *    khoi:[{ id, tu, den, bs, left, rong, nhan }]  — khoảng người khác dùng; nhan = chữ hiện trong khối ('' khi hẹp, 'Khác' khi không có bs),
 *    vach:[{ id, gio, left, rong, trung }]          — giờ của mình,
 *    tam:[{ id, gio, left, rong }]                  — giờ xem trước, CHỈ giờ nằm trong thanh,
 *    moc:[{ gio, left, cho:'dau'|'giua'|'cuoi' }]   — nhãn dưới thanh; nhãn giữa chỉ nằm trong 24–76% để không đè hai đầu }.
 */
export function thanhGio(dong, khoang, moc, duKien) {
  const nhom = taoNhom();
  const ds = Array.from(dong || []);
  const ks = Array.from(khoang || []);
  const cap = duKien instanceof Map ? [...duKien] : duKien && typeof duKien === 'object' ? Object.entries(duKien) : [];
  const r = rs.thanh_gio(dsGioDong(ds), nhomCua(ds, nhom), phangKhoang(ks), nhomCua(ks, nhom), mocDung(moc), cap.map(([, g]) => (coGio(g) ? g : -1)));
  if (!r.coGio) return { coGio: false, khoi: [], vach: [], tam: [], moc: [] };
  return {
    coGio: true,
    dau: r.dau,
    cuoi: r.cuoi,
    tong: r.tong,
    khoi: r.khoi.map(({ i, left, rong, coNhan, nhip }) => {
      const k = ks[i];
      return { id: k.id, tu: k.tu, den: k.den, buoc: buocKhoang(k), bs: k.bs || '', left, rong, nhan: coNhan ? k.bs || 'Khác' : '', nhip };
    }),
    vach: r.vach.map(({ i, left, rong, trung }) => ({ id: ds[i].id, gio: ds[i].gio, left, rong, trung })),
    tam: r.tam.map(({ i, left, rong }) => ({ id: cap[i][0], gio: cap[i][1], left, rong })),
    moc: r.moc,
  };
}

/**
 * Chia bé hôm nay theo phòng để vẽ và để chia giờ: thứ tự phòng (rooms đã sắp, vd. roomsHomNay), rồi thứ tự bé trong phòng
 * (patients giữ nguyên thứ tự đã sắp). Phòng không có bé thì bỏ. Bé không thuộc phòng nào trong rooms (hoặc không có phòng)
 * vào nhóm cuối "Chưa có phòng". Trả { nhom: [{ id, ten, ds }], ds: [bé theo thứ tự chia], tenPhong: Map idBe → tên phòng }.
 */
export function beTheoPhong(rooms, patients) {
  const theo = new Map();
  for (const p of patients || []) {
    if (!p || p.deleted) continue;
    const k = p.roomId ?? '';
    if (!theo.has(k)) theo.set(k, []);
    theo.get(k).push(p);
  }
  const nhom = [];
  const dung = new Set();
  for (const r of rooms || []) {
    if (!r || dung.has(r.id)) continue;
    const ds = theo.get(r.id);
    if (!ds || !ds.length) continue;
    dung.add(r.id);
    const ten = String(r.name ?? '');
    nhom.push({ id: r.id, ten: r.daXoa && !/đã xoá/.test(ten) ? ten + ' (đã xoá)' : ten, ds });
  }
  const lac = [];
  for (const [k, ds] of theo) if (!dung.has(k)) lac.push(...ds);
  if (lac.length) nhom.push({ id: '__khong-phong', ten: 'Chưa có phòng', ds: lac });
  const tenPhong = new Map();
  for (const g of nhom) for (const p of g.ds) tenPhong.set(p.id, g.ten);
  return { nhom, ds: nhom.flatMap((g) => g.ds), tenPhong };
}

// ---------- Cho ô giờ ở tab Khám (đợt 3) ----------
// Chữ lý do trùng giờ dùng chung với tab Giờ (Gio.jsx) và hộp cảnh báo của ô giờ (GioKham.jsx).
export const CHUA_MA = 'Chưa có mã';

// Khoảng → '07h30–07h45'; giờ lẻ (tu = den) → '08h50'. Không kèm bước, không kèm bác sĩ.
export const chuKhoang = (k) => (k.tu === k.den ? chuGio(k.tu) : chuGio(k.tu) + '–' + chuGio(k.den));
// ' cách 5 phút' khi có bước, '' khi liền.
export const chuBuoc = (k) => (buocKhoang(k) > 1 ? ' cách ' + buocKhoang(k) + ' phút' : '');
// Khoảng người khác dùng → '07h30–07h45 (BS A)', '09h00–09h30 cách 5 phút (BS E)', '08h50 (BS C)' (không có tên bác sĩ thì bỏ phần trong ngoặc).
export const tenKhoang = (k) => chuKhoang(k) + chuBuoc(k) + (k.bs ? ' (' + k.bs + ')' : '');

// Một chỗ trùng (phần tử của loiGio) → chữ ngắn (trong danh sách) và chữ dài (trong bảng / hộp cảnh báo). dongMa: id → mã.
export const chuLoiNgan = (e, dongMa) => (e.kieu === 'be' ? 'Trùng giờ với ' + (dongMa(e.id) || CHUA_MA) : 'Giờ ' + (e.bs || 'người khác') + ' đã dùng');
export const chuLoiDai = (e, t, dongMa) => (e.kieu === 'be'
  ? 'Trùng giờ nhập với ' + (dongMa(e.id) || CHUA_MA) + ', ' + chuGio(t)
  : e.tu === e.den ? 'Trùng giờ người khác đã dùng ' + tenKhoang(e) : 'Nằm trong khoảng đã có người dùng ' + tenKhoang(e));

/**
 * Việc cần làm khi rời ô giờ của một bé (hàm thuần): chu = chữ trong ô, goc = giờ đang lưu (phút | null).
 * Trả { kieu, v?, loi? }: 'giu' (không đổi gì), 'xoa' (ô rỗng: xoá giờ), 'sai' (chữ sai: không lưu),
 * 'luu' (giờ mới, không trùng), 'hoi' (giờ mới nhưng trùng: phải hỏi trước, loi = các chỗ trùng).
 */
export function xuLyGoGio({ chu, goc, id, dong, khoang, moc } = {}) {
  const g = coGio(goc) ? goc : null;
  const v = docGio(chu);
  if (v === g) return { kieu: 'giu' };
  if (v === null) return { kieu: 'xoa' };
  if (Number.isNaN(v)) return { kieu: 'sai' };
  const loi = loiGio({ id, gio: v }, dong, khoang, moc);
  return loi.length ? { kieu: 'hoi', v, loi } : { kieu: 'luu', v };
}

/**
 * Chữ của hộp cảnh báo trùng giờ (hàm thuần): ma = mã bé, v = giờ định lưu, goc = giờ đang lưu, loi = loiGio(v), dongMa: id → mã.
 * Trả { tieuDe, lyDo: [chữ có dấu chấm], nutGiu, nutLuu }.
 */
export function noiDungCanhBao({ ma, v, goc, loi, dongMa }) {
  return {
    tieuDe: 'Trùng giờ: ' + (ma || CHUA_MA) + ' - ' + chuGio(v),
    lyDo: (loi || []).map((e) => chuLoiDai(e, v, dongMa) + '.'),
    nutGiu: coGio(goc) ? 'Giữ giờ cũ ' + chuGio(goc) : 'Bỏ, không ghi giờ',
    nutLuu: 'Vẫn lưu ' + chuGio(v)
  };
}