// Cơ sở dữ liệu trên máy (IndexedDB qua Dexie).
// 4 bảng theo tài liệu thiết kế (bỏ bảng users vì app dùng một người) + bảng meta.
import Dexie from 'dexie';

export const db = new Dexie('ghichu-sosinh');

// Chỉ liệt kê các cột cần TÌM/LỌC; các cột khác (nội dung, ghi chú...) vẫn lưu bình thường.
db.version(1).stores({
  tasks: 'id, date, zone, updatedAt',                          // mục Việc
  rooms: 'id, order, updatedAt',                               // danh sách phòng
  exam_patients: 'id, examDate, roomId, [examDate+roomId], updatedAt', // bé trong ngày khám
  patient_todos: 'id, patientId, updatedAt',                   // việc cần làm của bé
  meta: 'key'                                                  // cài đặt: deviceId, thư mục sao lưu...
});

// Khi thêm bảng/cột tìm kiếm sau này: thêm db.version(N).stores({...}) bên dưới, KHÔNG sửa version(1).

// Bác sĩ duyệt 28/10/2026 (v8 đợt 2): bảng viết tắt. Chỉ khai báo bảng mới; Dexie giữ nguyên các bảng và dữ liệu cũ.
db.version(2).stores({
  abbrevs: 'id, key, updatedAt'                                // thư viện viết tắt: key (chữ thường, không có '/'), text
});

// Bác sĩ duyệt 25/11/2026 (tab Giờ đợt 1): bảng gio_may = khoảng giờ người khác dùng ('khoang') và bé ngoài tab Khám ('le').
// Chỉ khai báo bảng mới, KHÔNG .upgrade(): không chuyển đổi, không sửa, không xoá dòng cũ nào. gioNhap/gioKham của bé là trường thường, không đánh chỉ mục.
db.version(3).stores({
  gio_may: 'id, date, updatedAt'                               // date = ngày làm việc YYYY-MM-DD; loai: 'khoang' | 'le'
});

// Bác sĩ duyệt 11/12/2026 (tab Rule): quy_dinh = quy định, quy trình của khoa (nằm trong sao lưu hằng ngày);
// tep_dinh_kem = ảnh và tệp đính kèm, KHÔNG nằm trong sao lưu hằng ngày (sao lưu riêng, xem src/lib/sao-luu-tep.js). Chỉ khai báo bảng mới.
db.version(4).stores({
  quy_dinh: 'id, updatedAt',                                   // loai, ten, chuDe, nguon, nhac, den, ban: [{ id, tu, nd, tep: [mã tệp] }], tenTep
  tep_dinh_kem: 'id, updatedAt'                                // ten, loai, du (nội dung tệp)
});

export const DATA_TABLES = ['tasks', 'rooms', 'exam_patients', 'patient_todos', 'abbrevs', 'gio_may', 'quy_dinh'];
export const ZONES = ['NICU', 'CT', 'KAN', 'PS', 'PM', 'Ngoại Trú', 'DV', 'HP', 'HS'];
// Khu cũ: chỉ hiện (chip + nhóm) khi còn việc chưa xoá mang khu này; không có trong ô chọn khu khi thêm việc.
export const LEGACY_ZONES = ['BM', 'PS-PM'];

// crypto.randomUUID chỉ có trên HTTPS/localhost; khi thử qua IP mạng nội bộ (http) thì dùng dự phòng.
export function uuid() {
  if (globalThis.crypto?.randomUUID) return crypto.randomUUID();
  const b = crypto.getRandomValues(new Uint8Array(16));
  b[6] = (b[6] & 0x0f) | 0x40;
  b[8] = (b[8] & 0x3f) | 0x80;
  const h = [...b].map((x) => x.toString(16).padStart(2, '0')).join('');
  return `${h.slice(0, 8)}-${h.slice(8, 12)}-${h.slice(12, 16)}-${h.slice(16, 20)}-${h.slice(20)}`;
}

let cachedDeviceId;
export async function getDeviceId() {
  if (cachedDeviceId) return cachedDeviceId;
  const row = await db.meta.get('deviceId');
  if (row) return (cachedDeviceId = row.value);
  cachedDeviceId = uuid();
  await db.meta.put({ key: 'deviceId', value: cachedDeviceId });
  return cachedDeviceId;
}

export async function getMeta(key) {
  return (await db.meta.get(key))?.value;
}
export async function setMeta(key, value) {
  await db.meta.put({ key, value });
}

// Mọi thao tác ghi đều đi qua 3 hàm dưới để luôn có updatedAt + deviceId (cần cho việc gộp dữ liệu).
export async function addRow(table, fields) {
  const row = {
    id: uuid(),
    ...fields,
    deleted: false,
    createdAt: Date.now(),
    updatedAt: Date.now(),
    deviceId: await getDeviceId()
  };
  await db[table].add(row);
  return row;
}

export async function updateRow(table, id, changes) {
  await db[table].update(id, {
    ...changes,
    updatedAt: Date.now(),
    deviceId: await getDeviceId()
  });
}

// Không xoá hẳn: đánh dấu deleted để khi nhập file từ máy kia, dòng đã xoá không "sống lại".
export function softDelete(table, id) {
  return updateRow(table, id, { deleted: true });
}

// Xin trình duyệt giữ dữ liệu lâu dài (không tự xoá khi máy thiếu dung lượng).
export async function requestPersistentStorage() {
  if (!navigator.storage?.persist) return false;
  if (await navigator.storage.persisted()) return true;
  return navigator.storage.persist();
}
