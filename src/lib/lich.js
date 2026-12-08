// Lịch (v9.5). Hàm thuần: không chạm giao diện hay CSDL. Ngày là chuỗi 'YYYY-MM-DD' theo giờ máy.
// Từ 08/12/2026 (giai đoạn 1): phép tính do Rust làm (rust/src/danh_sach.rs); ở đây lọc dòng còn sống và đổi kết quả về như cũ.
import { alive } from './chung.js';
import rs from './rust.js';

const thanhObject = (cap) => {
  const out = {};
  for (const [k, n] of cap) out[k] = n;
  return out;
};
const ngayCua = (d) => (typeof d === 'string' ? d : d ? String(d) : '');

/**
 * Các ô của một tháng, T2 là đầu tuần, Chủ nhật ở cột cuối (chỉ số 6).
 * Trả về mảng các hàng (4 đến 6 hàng), mỗi hàng 7 ô { iso, ngay, trongThang, laChuNhat }.
 * Ô thuộc tháng trước/sau (để đủ hàng) có trongThang = false.
 * @param nam   năm đầy đủ, ví dụ 2026
 * @param thang 1..12
 */
export function taoOThang(nam, thang) {
  return rs.tao_o_thang(nam, thang);
}

/** { [iso]: số việc chưa xong } cho các ngày có việc chưa xong. Bỏ việc đã xong và dòng đã xoá. */
export function demViecChuaXong(tasks) {
  return thanhObject(rs.dem_theo_ngay([...tasks].filter((t) => alive(t) && !t.done).map((t) => ngayCua(t.date))));
}

/** Ngày LỚN NHẤT trước hôm nay còn việc chưa xong; không có thì null. */
export function ngaySotGanNhat(tasks, today) {
  return rs.ngay_sot_gan_nhat([...tasks].filter((t) => alive(t) && !t.done).map((t) => ngayCua(t.date)), String(today)) ?? null;
}

/** { [iso]: số bé đã khám } (done = true), không tính dòng đã xoá. Tính theo examDate. */
export function demBeDaKham(patients) {
  return thanhObject(rs.dem_theo_ngay([...patients].filter((p) => alive(p) && p.done === true).map((p) => ngayCua(p.examDate))));
}

/**
 * Chọn khoảng ngày trên lịch. tt = { dau, cuoi } (null/undefined = chưa chọn). Trả trạng thái mới.
 * - chưa chọn → đặt đầu.
 * - đã có đầu, chưa cuối: chạm đúng ngày đầu → khoảng 1 ngày; chạm ngày sớm hơn → tự đảo; sau đó → đủ hai đầu.
 * - đã đủ hai đầu → bắt đầu lại từ ngày vừa chạm.
 */
export function chonKhoang(tt, iso) {
  const dau = tt?.dau ?? null, cuoi = tt?.cuoi ?? null;
  const cach = rs.chon_khoang(dau ? String(dau) : null, !!cuoi, typeof iso === 'string' ? iso : null);
  return [{ dau: iso, cuoi: null }, { dau, cuoi: dau }, { dau: iso, cuoi: dau }, { dau, cuoi: iso }][cach];
}

/** Số ngày của khoảng a..b, tính cả hai đầu. Đếm theo ngày lịch nên không lệch khi qua tháng, qua năm hay đổi giờ. */
export function soNgayKhoang(a, b) {
  return rs.so_ngay_khoang(a, b);
}
