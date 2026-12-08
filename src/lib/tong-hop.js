// Tổng hợp y lệnh nhiều ngày (v9.5). Hàm thuần, không chạm giao diện hay CSDL.
// Tuổi của MỖI dòng bé tính theo examDate của chính dòng đó (không dùng hôm nay, không dùng đầu/cuối khoảng).
import { tuoiCuaDong } from './clinical.js';
import { parseIso } from './dates.js';
import { khoaBe } from './thu-tu.js';
import { alive, soViecCuaBe } from './chung.js';
import rs from './rust.js';

const TEN_PHONG_MAT = 'Phòng đã xoá';

/**
 * Các phòng cần hiện khi xem bé (kể cả bé ở phòng đã xoá): phòng còn sống theo thứ tự,
 * rồi phòng đã xoá mà có bé, rồi phòng không tìm thấy (tên 'Phòng đã xoá').
 * Gọi lại với kết quả của chính nó vẫn ra đúng kết quả đó.
 */
export function phongChoXem(tatCaPhong, patients) {
  const theoOrder = (ds) => ds
    .map((r, i) => [r, i])
    .sort((a, b) => ((a[0].order || 0) - (b[0].order || 0)) || (a[1] - b[1]))
    .map(([r]) => r);
  const coBe = new Set(patients.map((p) => p.roomId));
  const biet = new Set(tatCaPhong.map((r) => r.id));
  const song = theoOrder(tatCaPhong.filter(alive));
  const daXoa = theoOrder(tatCaPhong.filter((r) => !alive(r) && coBe.has(r.id)));
  const matDau = [...coBe].filter((id) => !biet.has(id)).sort()
    .map((id) => ({ id, name: TEN_PHONG_MAT, order: Number.MAX_SAFE_INTEGER, deleted: true }));
  return [...song, ...daXoa, ...matDau];
}

/**
 * @param tuNgay, denNgay  'YYYY-MM-DD' (đưa ngược vẫn được)
 * @param rooms            tất cả phòng (kể cả đã xoá); hàm tự dùng phongChoXem
 * @param patients         bé của khoảng (mọi ngày); dòng đã xoá và bé ngoài khoảng bị bỏ
 * @param todosByPid       { [patientId]: việc[] }; việc đã xoá bị bỏ
 * @param cachXep          'ngay' | 'ma'
 * @returns { text, soNgay, soLuot, soMaGiuong, soBeChuaCoMa }
 *   soNgay = số ngày của khoảng (cả hai đầu); soLuot = số dòng bé; soMaGiuong = số nhóm phòng + mã (bé không mã mỗi dòng một nhóm).
 * Từ 08/12/2026 (giai đoạn 1): nhóm theo phòng + mã, xếp (G2 trước G10) và soạn chữ do Rust làm (rust/src/tong_hop.rs).
 */
export function tongHopNhieuNgay({ tuNgay, denNgay, rooms, patients, todosByPid, cachXep = 'ma' }) {
  const [tu, den] = tuNgay <= denNgay ? [tuNgay, denNgay] : [denNgay, tuNgay];
  const ps = patients.filter((p) => alive(p) && p.examDate >= tu && p.examDate <= den);
  const dsPhong = phongChoXem(rooms, ps);
  const thuTuPhong = new Map(dsPhong.map((r, i) => [r.id, i]));

  // Mỗi dòng bé: tuổi tính theo ngày của chính dòng đó, việc còn sống đã xếp; Rust soạn phần còn lại
  const dong = ps.map((p) => {
    const todos = (todosByPid?.[p.id] || []).filter(alive).sort(soViecCuaBe);
    const c = tuoiCuaDong(p, parseIso(p.examDate)); // v9.6: ngày tính tuổi = ngayTinhTuoi(p) (bé sinh sau nửa đêm)
    return {
      exam: p.examDate,
      phong: thuTuPhong.get(p.roomId),
      ma: String(p.code || ''),
      pma: c.err ? null : c.pma,
      can: p.wt ? String(p.wt) : null,
      ghi_chu: typeof p.note === 'string' ? p.note : null,
      viec: todos.map((t) => ({ text: String(t.text), done: !!t.done })),
      khoa: khoaBe(p)
    };
  });
  return rs.tong_hop_nhieu_ngay({ tu, den, ten_phong: dsPhong.map((r) => String(r.name)), dong, theo_ngay: cachXep === 'ngay' });
}
