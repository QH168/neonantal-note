// Logic gộp dữ liệu khi nhập file sao lưu. Không phụ thuộc trình duyệt nên chạy thử được bằng Node.
import rs from './rust.js';

export const BACKUP_FORMAT = 'ghichu-sosinh-backup';
export const BACKUP_VERSION = 1;

/**
 * Gộp các dòng nhập vào với dòng đang có trên máy, theo quy tắc "bản sửa sau cùng thắng".
 * Từ 08/12/2026 (giai đoạn 1): Rust quyết định dòng nào được ghi (rust/src/gop.rs); các dòng vẫn là đồ vật gốc
 * trong file, giữ đủ mọi ô.
 * @param {Array} localRows   các dòng hiện có trên máy (có thể chứa undefined nếu không tìm thấy)
 * @param {Array} incomingRows các dòng trong file
 * @returns {{ toPut: Array, added: number, updated: number, skipped: number }}
 */
export function mergeRows(localRows, incomingRows) {
  const local = [...localRows].filter((r) => r && typeof r.id === 'string'); // id không phải chuỗi không bao giờ khớp dòng nhập
  const vao = [...incomingRows];
  const so = (v) => Number(v ?? 0);
  const kq = rs.gop_dong(local.map((r) => r.id), Float64Array.from(local, (r) => so(r.updatedAt)),
    vao.map((r) => (r && typeof r.id === 'string' ? r.id : null)), Float64Array.from(vao, (r) => so(r?.updatedAt)));
  return { toPut: kq.ghi.map((i) => vao[i]), added: kq.added, updated: kq.updated, skipped: kq.skipped };
}

/** Kiểm tra file sao lưu có đúng định dạng không; trả về thông báo lỗi hoặc null. */
export function validateBackup(data, tables) {
  const bang = [...tables];
  const coBang = !!data?.tables && typeof data.tables === 'object';
  const tinhTrang = bang.map((t) => {
    if (!coBang) return 0;
    const v = data.tables[t];
    return v === undefined ? 0 : Array.isArray(v) ? 1 : 2;
  });
  return rs.kiem_file_sao_luu(!!data, typeof data?.format === 'string' ? data.format : null, Number(data?.version),
    coBang, bang.map(String), Uint8Array.from(tinhTrang)) ?? null;
}

/** Tên file: ghichu_2026-10-19_2255_iphone.json */
export function backupFileName(date = new Date(), label = '') {
  return rs.ten_file_sao_luu(date.getFullYear(), date.getMonth() + 1, date.getDate(), date.getHours(), date.getMinutes(), String(label));
}
