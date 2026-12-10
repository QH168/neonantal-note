// Sao lưu ảnh và tệp đính kèm, TÁCH RIÊNG với file sao lưu hằng ngày (bác sĩ chọn 10/12/2026).
// Gói là file .zip không nén, do Rust viết và kiểm lỗi (rust/src/kho_tep.rs); mở được bằng Windows.
// Trong gói: muc-luc.json và thư mục tep/. Không đụng tới cơ sở dữ liệu và file sao lưu hằng ngày.
import rs from './rust.js';
import { p2 } from './dates.js';

const DINH_DANG = 'ghichu-sosinh-tep';
const BAN = 1;
const byteCua = async (blob) => new Uint8Array(await blob.arrayBuffer());

/** Tên gói: ghichu-tep_2026-12-10_2305_iphone.zip */
export const tenGoi = (d = new Date(), may = '') =>
  `ghichu-tep_${d.getFullYear()}-${p2(d.getMonth() + 1)}-${p2(d.getDate())}_${p2(d.getHours())}${p2(d.getMinutes())}${may ? '_' + may : ''}.zip`;

/** Đóng gói. tep: [{ id, ten, loai, updatedAt, blob }]. Trả về Blob; mỗi lúc chỉ đọc một tệp vào bộ nhớ. */
export async function dongGoiTep(tep, now = new Date()) {
  const goi = new rs.GoiTep(now.getFullYear(), now.getMonth() + 1, now.getDate(), now.getHours(), now.getMinutes());
  try {
    const phan = [];
    const muc = [];
    for (const [i, t] of tep.entries()) {
      const trongGoi = `tep/${String(i + 1).padStart(3, '0')} ${rs.ten_tep_sach(String(t.ten ?? ''))}`;
      phan.push(goi.them(trongGoi, await byteCua(t.blob)), t.blob);
      muc.push({ id: t.id, ten: t.ten, loai: t.loai || t.blob.type || '', updatedAt: t.updatedAt || 0, trongGoi });
    }
    const ml = new TextEncoder().encode(JSON.stringify({ format: DINH_DANG, version: BAN, exportedAt: now.toISOString(), tep: muc }));
    phan.push(goi.them('muc-luc.json', ml), ml, goi.cuoi());
    return new Blob(phan, { type: 'application/zip' });
  } finally {
    goi.free();
  }
}

/**
 * Mở gói và kiểm từng tệp. Trả { tep: [{ id, ten, loai, updatedAt, blob }], hong: [tên tệp bị hỏng] }.
 * Gói sai hoặc tải thiếu thì báo lỗi bằng lời; một tệp hỏng không làm mất các tệp còn lại.
 */
export async function moGoiTep(goi) {
  const duoi = await byteCua(goi.slice(Math.max(0, goi.size - 65557)));
  const [viTri, dai] = rs.goi_tim_muc_luc(duoi, goi.size);
  const muc = new Map(rs.goi_doc_muc_luc(await byteCua(goi.slice(viTri, viTri + dai))).map((m) => [m.ten, m]));
  const lay = async (m) => {
    const a = m.viTri + rs.goi_do_dai_dau(await byteCua(goi.slice(m.viTri, m.viTri + 30)));
    const d = await byteCua(goi.slice(a, a + m.dai));
    if (d.length !== m.dai || rs.goi_crc(d) !== m.crc) throw new Error('Tệp trong gói bị hỏng.');
    return d;
  };
  const m0 = muc.get('muc-luc.json');
  if (!m0) throw new Error('Tệp này không phải gói ảnh và tệp đính kèm của app.');
  let ml;
  try {
    ml = JSON.parse(new TextDecoder().decode(await lay(m0)));
  } catch {
    throw new Error('Gói tệp đính kèm bị hỏng hoặc tải chưa xong. Lấy lại gói từ OneDrive.');
  }
  if (ml?.format !== DINH_DANG || !Array.isArray(ml.tep)) throw new Error('Tệp này không phải gói ảnh và tệp đính kèm của app.');
  if (!(Number(ml.version) <= BAN)) throw new Error('Gói được tạo từ phiên bản app mới hơn. Hãy cập nhật app trước.');
  const kq = { tep: [], hong: [] };
  for (const t of ml.tep) {
    if (!t || typeof t.id !== 'string') continue;
    const ten = typeof t.ten === 'string' ? t.ten : 'tep';
    const loai = typeof t.loai === 'string' ? t.loai : '';
    try {
      kq.tep.push({ id: t.id, ten, loai, updatedAt: Number(t.updatedAt) || 0, blob: new Blob([await lay(muc.get(t.trongGoi))], { type: loai }) });
    } catch {
      kq.hong.push(ten);
    }
  }
  return kq;
}

const khongCo = (ds, trong) => {
  const co = new Set(trong);
  return ds.filter((id) => !co.has(id));
};
/** Mã tệp đang dùng nhưng chưa có trong lần sao lưu nào (dòng nhắc "Còn n tệp đính kèm chưa sao lưu"). */
export const tepChuaSaoLuu = (dangDung, daSaoLuu) => khongCo(dangDung, daSaoLuu);
/** Mã tệp đang dùng nhưng máy này không có nội dung (khôi phục mà thiếu gói tệp). */
export const tepThieu = (dangDung, coTrongMay) => khongCo(dangDung, coTrongMay);
