// Sao lưu và nhập gói ảnh, tệp đính kèm của tab Rule (TÁCH RIÊNG với file sao lưu hằng ngày, bác sĩ chọn 10/12/2026).
// Đóng và mở gói .zip: src/lib/tep-dinh-kem.js (Rust). Ở đây chỉ đọc bảng tep_dinh_kem và nhớ tệp nào đã sao lưu (meta 'tepDaSaoLuu', riêng từng máy).
import { db, getMeta, setMeta } from '../db.js';
import { luuTepTuGoi } from './actions.js';
import { alive } from './chung.js';
import { isIOS } from './backup.js';
import { tepDangDung } from './quy-dinh.js';
import { dongGoiTep, moGoiTep, tenGoi } from './tep-dinh-kem.js';

/** Đóng gói mọi tệp đang dùng. Trả { file, ids }; ids rỗng thì không có gì để sao lưu. */
export async function chuanBiGoiTep() {
  const dung = tepDangDung(await db.quy_dinh.filter(alive).toArray());
  const tep = (await db.tep_dinh_kem.bulkGet(dung)).filter(Boolean)
    .map((t) => ({ id: t.id, ten: t.ten, loai: t.loai, updatedAt: t.updatedAt, blob: new Blob([t.du], { type: t.loai }) }));
  const goi = await dongGoiTep(tep);
  return { file: new File([goi], tenGoi(new Date(), isIOS() ? 'iphone' : 'pc'), { type: 'application/zip' }), ids: tep.map((t) => t.id) };
}

export async function danhDauTepDaSaoLuu(ids) {
  await setMeta('tepDaSaoLuu', [...new Set([...((await getMeta('tepDaSaoLuu')) || []), ...ids])]);
}

/** Nhập gói: tệp máy đã có thì giữ nguyên. Trả { them, daCo, hong: [tên] }. */
export async function nhapGoiTep(file) {
  const { tep, hong } = await moGoiTep(file);
  const them = await luuTepTuGoi(await Promise.all(tep.map(async (t) => ({ id: t.id, ten: t.ten, loai: t.loai, updatedAt: t.updatedAt, du: await t.blob.arrayBuffer() }))));
  await danhDauTepDaSaoLuu(tep.map((t) => t.id)); // đã nằm trong một gói rồi
  return { them, daCo: tep.length - them, hong };
}
