// Thứ tự bé trong một ngày khám. Hàm thuần, không chạm CSDL/giao diện.
// Luật: bé có `order` (số) đứng trước bé không có `order`; trong mỗi nhóm
// xếp theo order (nhóm có) rồi createdAt, cuối cùng theo id để không bao giờ ngẫu nhiên.
// Bé cũ chưa có order (cả ngày cũ) vì vậy giữ đúng thứ tự createdAt như trước.

// Từ 08/12/2026 (giai đoạn 1): luật xếp do Rust làm (rust/src/danh_sach.rs); ở đây chỉ rút khoá xếp của từng bé.
import rs from './rust.js';

const coOrder = (p) => typeof p?.order === 'number' && Number.isFinite(p.order);
const so = (x) => (typeof x === 'number' && Number.isFinite(x) ? x : 0);
/** Khoá xếp của một bé cho phần Rust. */
export const khoaBe = (p) => ({ co: coOrder(p), order: coOrder(p) ? p.order : 0, tao: so(p?.createdAt), id: String(p?.id ?? '') });

export function soSanhBe(a, b) {
  return rs.so_sanh_be(khoaBe(a), khoaBe(b));
}

/** Trả về bản sao đã sắp, không đổi mảng gốc. */
export const sapBe = (list) => {
  const ds = [...list];
  return Array.from(rs.sap_be(ds.map(khoaBe)), (i) => ds[i]);
};

/** Số thứ tự cho bé mới thêm vào ngày đã có các bé `existing`: nằm sau mọi bé hiện có. */
export function orderTiepTheo(existing) {
  return rs.order_tiep_theo(Float64Array.from(existing, (p) => (coOrder(p) ? p.order : NaN)));
}
