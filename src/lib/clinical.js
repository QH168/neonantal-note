// Tính tuần tuổi và soạn tổng hợp y lệnh. Giữ đúng quy tắc của prototype.
// Từ 08/12/2026 (giai đoạn 1): phép tính nằm trong phần Rust (rust/src/lam_sang.rs); tệp này chỉ đổi dữ liệu của app
// sang dạng Rust cần (chuỗi, ngày lịch) rồi đổi kết quả về như cũ. Tên hàm, tham số và kết quả không đổi.
import { ngayLichCuaMs } from './dates.js';
import { nhomTheo } from './chung.js';
import rs from './rust.js';

const nam = (d) => [d.getFullYear(), d.getMonth() + 1, d.getDate()];

/**
 * Đọc tuổi thai lúc sinh. Chấp nhận: 346, 34w6d, 34w6, 34+6, 34 6, 34.6, 34,6, 34/6, 34 (= 34w0d).
 * Trả về { w, d, days } hoặc null nếu không hợp lệ.
 */
export function parseGa(ga) {
  return rs.doc_tuoi_thai(String(ga || ''));
}

/**
 * Đọc ngày sinh. Chấp nhận: 0810, 08/10, 8/10, 8-10, 8.10, 08/10/2026, 081026, 08102026.
 * Không ghi năm: lấy năm nay, nếu ra ngày tương lai thì lùi về năm trước.
 */
export function parseDob(dob, now = new Date()) {
  const r = rs.doc_ngay_sinh(String(dob || ''), ...nam(now));
  return typeof r === 'string' ? { err: r } : { date: new Date(r[0], r[1] - 1, r[2]) };
}

export function gaFmt(ga) {
  return rs.ghi_tuoi_thai(String(ga || ''));
}

/**
 * Ngày tuổi và tuổi thai hiệu chỉnh.
 * dob dạng ddmm; năm = năm nay, nếu ra ngày tương lai thì lùi về năm trước.
 */
export function calcAge(p, now = new Date()) {
  return rs.tinh_tuoi(String(p.ga || ''), String(p.dob || ''), ...nam(now));
}

/** Hai ngày của một dòng bé mà phần Rust cần: ngày khám (chuỗi) và ngày lịch lúc tạo dòng (giờ máy). */
function haiNgay(p) {
  const exam = typeof p?.examDate === 'string' ? p.examDate : null;
  const c = p?.createdAt;
  const ngayTao = typeof c === 'number' && Number.isFinite(c) && c > 0 ? ngayLichCuaMs(c) : null;
  return [exam, ngayTao];
}

/**
 * Ngày dùng để tính tuổi cho một DÒNG BÉ ĐÃ QUA (xem lại ngày trước, tổng hợp nhiều ngày, giao tour) — v9.6.
 * Bé ghi sau nửa đêm thuộc ngày làm việc trước (examDate lùi một ngày) nhưng sinh ra "hôm nay" theo lịch; tính tuổi theo
 * examDate thì ngày sinh rơi vào tương lai và parseDob lùi một năm (ra ~364 ngày). Nên lấy ngày lịch (giờ máy) của createdAt
 * nếu muộn hơn examDate, không thì examDate. Không có createdAt hợp lệ → examDate. Thiếu cả hai → null.
 * Dòng cũ tạo đúng ngày: createdAt cùng ngày với examDate nên kết quả y như trước.
 * @returns 'YYYY-MM-DD' hoặc null
 */
export function ngayTinhTuoi(p) {
  return rs.ngay_tinh_tuoi(...haiNgay(p)) ?? null;
}

/**
 * Tuổi của một dòng bé đã qua, theo ngayTinhTuoi(p). Dòng không có ngày nào thì tính theo `now`.
 * Trả giống calcAge: { days, pma } hoặc { err }.
 */
export function tuoiCuaDong(p, now = new Date()) {
  return rs.tuoi_cua_dong(String(p.ga || ''), String(p.dob || ''), ...haiNgay(p), ...nam(now));
}

/**
 * Soạn văn bản tổng hợp y lệnh.
 * @param rooms     phòng theo thứ tự
 * @param patients  bệnh nhân hôm nay
 * @param todosByPid { [patientId]: todo[] } (đã sắp thứ tự)
 */
export function buildSummary({ rooms, patients, todosByPid, now = new Date(), ngayTruoc = false }) {
  const theoPhong = nhomTheo(patients, (p) => p.roomId); // chia một lượt, không lọc lại cả danh sách cho từng phòng
  const phong = rooms.map((r) => ({
    ten: String(r.name),
    be: (theoPhong.get(r.id) || []).map((p) => {
      const [exam, ngayTao] = haiNgay(p);
      return {
        ma: p.code ? String(p.code) : null,
        can: p.wt ? String(p.wt) : null,
        ghi_chu: typeof p.note === 'string' ? p.note : null,
        ga: String(p.ga || ''),
        dob: String(p.dob || ''),
        exam,
        ngay_tao: ngayTao,
        viec_con: (todosByPid[p.id] || []).filter((t) => !t.done).map((t) => String(t.text))
      };
    })
  }));
  return rs.soan_tong_hop(phong, ...nam(now), !!ngayTruoc);
}

/** Chép văn bản vào bộ nhớ tạm; có cách dự phòng cho Safari cũ. */
export async function copyText(text) {
  try {
    if (navigator.clipboard?.writeText) {
      await navigator.clipboard.writeText(text);
      return true;
    }
  } catch { /* thử cách dưới */ }
  try {
    const ta = document.createElement('textarea');
    ta.value = text;
    ta.setAttribute('readonly', '');
    ta.style.position = 'fixed';
    ta.style.opacity = '0';
    document.body.appendChild(ta);
    ta.select();
    const ok = document.execCommand('copy');
    ta.remove();
    return ok;
  } catch {
    return false;
  }
}
