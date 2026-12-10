// Tab Khoa: quy định, quy trình (bác sĩ yêu cầu 10/12/2026). Phép tính viết bằng Rust (rust/src/quy_dinh.rs).
// Một quy định: { id, loai: 'qt' | 'qd', ten, chuDe, nguon, nhac, den, ban: [{ tu, nd, doi, tep: [mã tệp] }] }.
// tu, den: 'YYYY-MM-DD' hoặc null. tenTep (Map mã tệp → tên) chỉ để tìm và chép, không bắt buộc.
import rs from './rust.js';

const chu = (v) => (typeof v === 'string' ? v : '');
const ngay = (v) => chu(v) || undefined;
const choRust = (q, tenTep) => {
  const tep = (b) => (Array.isArray(b?.tep) ? b.tep.map(String) : []);
  return {
    loai: chu(q.loai), ten: chu(q.ten), chuDe: chu(q.chuDe), nguon: chu(q.nguon), nhac: !!q.nhac, den: ngay(q.den),
    ban: (q.ban || []).map((b) => ({ tu: ngay(b.tu), nd: chu(b.nd), tep: tep(b), tenTep: tep(b).map((id) => tenTep?.get(id)).filter(Boolean) }))
  };
};

/** Chia nhóm { cho, sap, dang, het }; mỗi dòng là { q, b } (quy định và bản gốc). xem: tra theo ngày. */
export function danhSachQuyDinh(ds, { loc = '', tim = '', xem = null, nay, tenTep } = {}) {
  const r = rs.qd_danh_sach(ds.map((q) => choRust(q, tenTep)), loc, tim, ngay(xem), nay);
  const doi = (m) => m.map(({ qd, ban }) => ({ q: ds[qd], b: ds[qd].ban[ban] }));
  return { cho: doi(r.cho), sap: doi(r.sap), dang: doi(r.dang), het: doi(r.het) };
}

/** Quy định bật nhắc và có bản bắt đầu đúng hôm nay (dòng nhắc ở tab Việc). */
export const nhacHomNay = (ds, nay) => rs.qd_nhac_hom_nay(ds.map((q) => choRust(q)), nay).map(({ qd, ban }) => ({ q: ds[qd], b: ds[qd].ban[ban] }));

/** Bản đang áp dụng ở một ngày, hoặc null. */
export function banLuc(q, iso) {
  const i = rs.qd_ban_luc(choRust(q), iso);
  return i === undefined ? null : q.ban[i];
}

/** Câu báo lỗi khi đặt ngày, hoặc null nếu được. ban: bản đang sửa (bỏ trống khi thêm bản mới). */
export function kiemNgayQuyDinh(q, tu, ban) {
  const i = q.ban.indexOf(ban);
  return rs.qd_kiem_ngay(choRust(q), i < 0 ? undefined : i, ngay(tu)) ?? null;
}

export const chuNgayApDung = (tu, nay) => rs.qd_chu_ngay(ngay(tu), nay);
export const cacDong = (nd) => rs.qd_cac_dong(chu(nd));
export const soanChepQuyDinh = (q, ban, tenTep) => rs.qd_soan_chep(choRust(q, tenTep), Math.max(0, q.ban.indexOf(ban)));
/** Mã các tệp còn được dùng trong mọi bản. */
export const tepDangDung = (ds) => rs.qd_tep_dang_dung(ds.map((q) => choRust(q)));
