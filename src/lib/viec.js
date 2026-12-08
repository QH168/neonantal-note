// Luật thuần cho tab Việc (nhãn, sắp xếp, khu hiển thị, đếm chạm). Không import db/React để Node kiểm được.
// Từ 08/12/2026 (giai đoạn 1): nhãn, thứ tự việc, khu cũ, đếm chạm và tên việc do Rust làm (rust/src/danh_sach.rs).
// Các hàm chỉ dựng đồ vật nhỏ (khuMacDinh, khiRoiOThemViec, khuDeChon, phanDoiNgayViec…) và gioXong (giờ máy) giữ ở đây.
import rs from './rust.js';

// 5 nhãn đầu giữ nguyên nghĩa và thứ tự (22/11: thêm VIP, G, ST và MT = biểu tượng máy tính, hiện bằng hình, không có chữ).
export const TAGS = ['NV', 'BM', 'CK', 'HC', 'XN', 'VIP', 'G', 'ST', 'MT'];
// Nhãn → số màu: giao diện dùng var(--pN). Bảng màu hiện có p1..p5 nên nhãn mới dùng lại số màu; muốn khác biệt hơn thì thêm --p6.. rồi đổi số ở đây.
export const TAG_COLOR = { NV: 1, BM: 2, CK: 3, HC: 4, XN: 5, VIP: 4, G: 3, ST: 2, MT: 1 };
// Nhãn hiện bằng biểu tượng thay vì chữ (giao diện vẽ hình theo tên biểu tượng, aria-label tiếng Việt do giao diện đặt).
export const TAG_BIEU_TUONG = { MT: 'may-tinh' };

// Việc mới có mảng tags (kể cả rỗng); việc cũ chỉ có urgency.
export const laViecMoi = (t) => Array.isArray(t?.tags);

// Lọc nhãn hợp lệ, bỏ trùng, xếp theo thứ tự TAGS.
const chuoi = (arr) => (Array.isArray(arr) ? arr : []).filter((x) => typeof x === 'string');
export const chuanHoaTags = (arr) => rs.chuan_hoa_tags(chuoi(arr));

// Trả mảng mới đã bật/tắt `tag` (không đổi mảng gốc). Nhãn lạ: bỏ qua.
export const batTatNhan = (tags, tag) => rs.bat_tat_nhan(chuoi(tags), typeof tag === 'string' ? tag : null);

// Chưa xong trước → createdAt tăng → id. Thiếu createdAt coi như 0.
const khoaViec = (t) => ({ xong: !!t.done, tao: Number(t.createdAt || 0), id: String(t.id ?? '') });
export const soSanhViec = (a, b) => rs.so_sanh_viec(khoaViec(a), khoaViec(b));

export const sapViec = (list) => {
  const ds = [...list];
  return Array.from(rs.sap_viec(ds.map(khoaViec)), (i) => ds[i]);
};

// Khu để hiện chip/nhóm: `zones` + khu cũ trong `legacy` đang còn ít nhất một việc chưa xoá.
// Truyền ZONES và LEGACY_ZONES từ db.js vào (viec.js không import db.js).
export const khuHienThi = (tasks, zones, legacy = []) => {
  const dangDung = (tasks || []).filter((t) => !t.deleted && typeof t.zone === 'string').map((t) => t.zone);
  const hien = rs.khu_cu_hien(zones.map(String), legacy.map(String), dangDung);
  return [...zones, ...legacy.filter((_, i) => hien[i])];
};

// `mocs`: các mốc thời gian chạm (ms). true nếu có >= n lần chạm nằm trong `cuaSo` ms
// tính tới mốc mới nhất (n=2 mở ghi chú, n=3 mở bảng nhãn).
export const boDemCham = (mocs, n, cuaSo = 1000) =>
  Array.isArray(mocs) && rs.bo_dem_cham(Float64Array.from(mocs, Number), Number(n), Number(cuaSo));

// Thêm một lần chạm vào danh sách, bỏ mốc quá cũ (giữ tối đa 8). Trả mảng mới.
export const themCham = (mocs, now, cuaSo = 1000) => {
  const ds = [...(mocs || [])];
  return [...Array.from(rs.them_cham(Float64Array.from(ds, Number), Number(now), Number(cuaSo)), (i) => ds[i]), now];
};

// Tên việc sau khi sửa: bỏ khoảng trắng 2 đầu. Rỗng → '' (nơi gọi không được ghi).
export const chuanTenViec = (s) => rs.chuan_ten_viec(String(s ?? ''));

// Giờ đánh dấu xong dạng "hh:mm" theo giờ máy (cho "Đã xong lúc 09:42"). Việc cũ chưa có doneAt (null/undefined/số lạ) → '' để chỉ ghi "Đã xong".
export const gioXong = (doneAt) => {
  if (typeof doneAt !== 'number' || !Number.isFinite(doneAt) || doneAt <= 0) return '';
  const d = new Date(doneAt);
  if (Number.isNaN(d.getTime())) return '';
  const hai = (n) => String(n).padStart(2, '0');
  return `${hai(d.getHours())}:${hai(d.getMinutes())}`;
};

// Khu mặc định của việc mới theo chip đang lọc: chip là một khu trong `zones` thì lấy khu đó;
// "Tất cả" hoặc khu cũ (vd. BM, không có trong `zones`) thì về khu đầu của `zones`.
export const khuMacDinh = (khuLoc, zones) => (zones.includes(khuLoc) ? khuLoc : zones[0]);

// Luật khi con trỏ rời ô thêm việc (iPhone). `chu` = chữ trong ô; `khuLoc` = chip đang lọc;
// `khuHienTai`, `nhanHienTai` = khu và nhãn việc mới đang chọn.
// Ô còn chữ (kể cả chỉ khoảng trắng thì tính là trống): vẫn bung, giữ nguyên khu và nhãn.
// Ô trống: thu lại, nhãn về trống, khu về theo chip đang lọc — để việc sau không mang nhãn hay khu đang bị ẩn.
export const khiRoiOThemViec = ({ chu, khuLoc, khuHienTai, nhanHienTai }, zones) =>
  chuanTenViec(chu) !== ''
    ? { thuLai: false, khu: khuHienTai, nhan: nhanHienTai }
    : { thuLai: true, khu: khuMacDinh(khuLoc, zones), nhan: [] };

// Các khu để chọn trong bảng chi tiết việc: `zones` + (nếu việc đang ở khu cũ không có trong `zones`, vd. BM) khu đó,
// để ô chọn khu không làm mất khu hiện tại.
export const khuDeChon = (zones, khuHienTai) =>
  khuHienTai && !zones.includes(khuHienTai) ? [...zones, khuHienTai] : [...zones];

// "Đã nhập máy" của việc (23/11): trường boolean `daNhapMay`, không đánh chỉ mục. Chưa từng đặt = chưa nhập.
// Phần thay đổi khi DỜI việc (cùng dòng, đổi ngày) sang ngày sau: đổi `date` và BỎ dấu nếu đang bật (ngày mới bắt đầu lại từ chưa nhập).
// Việc chưa bật thì chỉ đổi date (không ghi thêm trường).
export const phanDoiNgayViec = (viec, homNay) => (viec && viec.daNhapMay ? { date: homNay, daNhapMay: false } : { date: homNay });
// Phần thay đổi khi Hoàn tác dời: trả date cũ, và trả lại dấu nếu lúc dời đang bật (daNhapMayCu = true).
export const phanHoanTacDoiNgay = (daDoi) => (daDoi && daDoi.daNhapMayCu ? { date: daDoi.dateCu, daNhapMay: true } : { date: daDoi.dateCu });
