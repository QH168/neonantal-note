// Tiện ích ngày tháng. Dùng chuỗi 'YYYY-MM-DD' theo giờ máy (không dùng toISOString vì lệch UTC+7).
import { MOC_MAC_DINH } from './cai-dat.js';
import rs from './rust.js';
// Từ 08/12/2026 (giai đoạn 1): ngày làm việc, cộng ngày và cách ghi ngày do phần Rust tính (rust/src/ngay.rs).
// Các hàm đổi qua lại với Date của trình duyệt (isoOf, parseIso, ngayLichCuaMs) vẫn ở đây vì chúng dùng giờ máy.
export const p2 = (n) => String(n).padStart(2, '0');
export const isoOf = (d) => `${d.getFullYear()}-${p2(d.getMonth() + 1)}-${p2(d.getDate())}`;
export const todayIso = () => isoOf(new Date());

/** Ngày lịch (giờ máy, không UTC) của một mốc thời gian dạng mili giây. */
export const ngayLichCuaMs = (ms) => isoOf(new Date(ms));

/**
 * Ngày làm việc (v9.6) = ngày lịch của (giờ máy − mốc). Hàm thuần, nhận `now` (Date hoặc mili giây).
 * Tính trên giờ-phút của đồng hồ máy chứ không trừ mili giây, nên không lệch qua UTC hay giờ mùa hè.
 * mocPhut: số phút từ 00:00 (0, 360, 420, 480...). Không phải số hợp lệ thì dùng 420 (07:00); mốc 0 = ngày lịch.
 * Ví dụ: 02:30 ngày 05/11 với mốc 07:00 → '2026-11-04'; 07:00 ngày 05/11 → '2026-11-05'.
 */
export function ngayLamViec(now = new Date(), mocPhut = MOC_MAC_DINH) {
  const d = now instanceof Date ? now : new Date(now);
  return rs.ngay_lam_viec(d.getFullYear(), d.getMonth() + 1, d.getDate(), d.getHours(), d.getMinutes(),
    typeof mocPhut === 'number' ? mocPhut : NaN);
}

/**
 * Ba ngày cho giao diện: homNay (ngày làm việc), homQua (ngày làm việc trước) và ngayLich (ngày lịch của máy,
 * dùng để tính tuổi). Không tự đọc đồng hồ: phải truyền `now`.
 */
export function cacNgay(now, mocPhut) {
  const homNay = ngayLamViec(now, mocPhut);
  return { homNay, homQua: addDays(homNay, -1), ngayLich: isoOf(now instanceof Date ? now : new Date(now)) };
}

export const parseIso = (iso) => {
  const [y, m, d] = iso.split('-').map(Number);
  return new Date(y, m - 1, d);
};
export const addDays = (iso, n) => rs.cong_ngay(iso, n);
export const fmtLong = (d) => rs.ngay_dai(d.getFullYear(), d.getMonth() + 1, d.getDate());
export const fmtDM = (iso) => rs.ngay_thang(iso);
/** 'dd/mm/yyyy' của một ngày 'YYYY-MM-DD'. */
export const fmtDMY = (iso) => rs.ngay_thang_nam(iso);
