// Tab Khoa: luật ngày áp dụng và gói sao lưu tệp đính kèm (phần tính toán viết bằng Rust).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { danhSachQuyDinh, banLuc, kiemNgayQuyDinh, chuNgayApDung, soanChepQuyDinh, tepDangDung, nhacHomNay, cacDong } from '../src/lib/quy-dinh.js';
import { dongGoiTep, moGoiTep, tenGoi, tepChuaSaoLuu, tepThieu } from '../src/lib/tep-dinh-kem.js';

const NAY = '2026-12-10';
const ds = [
  { id: 'a', loai: 'qt', ten: 'Bàn giao bé', nhac: true, ban: [{ tu: '2026-03-25', nd: 'Cũ', tep: ['t1'] }, { tu: '2026-12-15', nd: 'Một\nHai', tep: ['t1', 't2'] }] },
  { id: 'b', loai: 'qd', ten: 'Giờ thăm bé', nhac: true, den: null, ban: [{ tu: NAY, nd: '' }] },
  { id: 'c', loai: 'qd', ten: 'Chờ ngày', ban: [{ tu: null }] },
  { id: 'd', loai: 'qt', ten: 'Phiếu giấy', den: '2026-11-01', ban: [{ tu: '2025-01-01', nd: 'x' }] }
];

test('tab Khoa: chia nhóm, trả đúng dòng gốc, dữ liệu thiếu ô không làm hỏng', () => {
  const r = danhSachQuyDinh(ds, { nay: NAY });
  const id = (m) => m.map((x) => x.q.id + (x.b.tu || ''));
  assert.deepEqual(id(r.sap), ['a2026-12-15']);
  assert.deepEqual(id(r.dang), ['b' + NAY, 'a2026-03-25']);
  assert.deepEqual(id(r.cho), ['c']);
  assert.deepEqual(id(r.het), ['d2025-01-01']);
  assert.equal(r.sap[0].q, ds[0], 'phải là dòng gốc');
  assert.equal(danhSachQuyDinh([], { nay: NAY }).dang.length, 0);
  assert.equal(danhSachQuyDinh([{ id: 'z' }], { nay: NAY }).dang.length, 0);
});

test('tab Khoa: tra ngày cũ thấy cả mục đã ngừng; tìm theo tên tệp, không cần dấu', () => {
  assert.deepEqual(danhSachQuyDinh(ds, { nay: NAY, xem: '2026-10-01' }).dang.map((x) => x.q.id), ['a', 'd']);
  const tenTep = new Map([['t2', 'Bảng kiểm.pdf']]);
  assert.deepEqual(danhSachQuyDinh(ds, { nay: NAY, tim: 'bang kiem', tenTep }).sap.map((x) => x.q.id), ['a']);
  assert.equal(danhSachQuyDinh(ds, { nay: NAY, loc: 'qd' }).sap.length, 0);
});

test('tab Khoa: bản theo ngày, kiểm ngày, chữ ngày, nhắc, chép', () => {
  assert.equal(banLuc(ds[0], '2026-12-15'), ds[0].ban[1]);
  assert.equal(banLuc(ds[2], NAY), null);
  assert.match(kiemNgayQuyDinh(ds[0], '2026-12-15'), /Chọn ngày khác/);
  assert.equal(kiemNgayQuyDinh(ds[0], '2026-12-15', ds[0].ban[1]), null);
  assert.equal(chuNgayApDung('2026-12-15', NAY), 'Còn 5 ngày');
  assert.equal(chuNgayApDung(null, NAY), 'Chưa rõ ngày');
  assert.deepEqual(nhacHomNay(ds, NAY).map((x) => x.q.id), ['b']);
  assert.equal(soanChepQuyDinh(ds[0], ds[0].ban[1], new Map([['t1', 'a.jpg']])), 'QUY TRÌNH: Bàn giao bé\nÁp dụng từ: 15/12/2026\n1. Một\n2. Hai\nTệp kèm: a.jpg');
  assert.deepEqual(cacDong(' a \n\n b'), ['a', 'b']);
  assert.deepEqual(tepDangDung(ds), ['t1', 't2']);
});

const bytes = (n) => Uint8Array.from({ length: n }, (_, i) => (i * 31) % 256);
const tep = () => [
  { id: 't1', ten: 'Giờ thăm bé.jpg', loai: 'image/jpeg', updatedAt: 5, blob: new Blob([bytes(5000)]) },
  { id: 't2', ten: 'Giờ thăm bé.jpg', loai: 'image/jpeg', updatedAt: 6, blob: new Blob([bytes(0)]) },
  { id: 't3', ten: 'a/../b.pdf', loai: 'application/pdf', updatedAt: 7, blob: new Blob([bytes(70000)]) }
];

test('gói tệp: đóng rồi mở lại giống từng byte, trùng tên vẫn đủ, giữ tên và loại', async () => {
  const r = await moGoiTep(await dongGoiTep(tep(), new Date(2026, 11, 10, 23, 5)));
  const ke = (m) => m.map((t) => [t.id, t.ten, t.loai, t.updatedAt]);
  assert.deepEqual(r.hong, []);
  assert.deepEqual(ke(r.tep), ke(tep()));
  for (const [i, t] of tep().entries()) assert.deepEqual(await r.tep[i].blob.arrayBuffer(), await t.blob.arrayBuffer());
  assert.equal((await moGoiTep(await dongGoiTep([]))).tep.length, 0);
});

test('gói tệp: gói sai, tải thiếu thì báo lỗi; một tệp hỏng không làm mất tệp khác', async () => {
  const g = await dongGoiTep(tep());
  await assert.rejects(moGoiTep(g.slice(0, g.size - 100)));
  await assert.rejects(moGoiTep(new Blob(['khong phai'])), /không phải gói/);
  await assert.rejects(moGoiTep(new Blob([])), /không phải gói/);
  const h = new Uint8Array(await g.arrayBuffer());
  h[2000] ^= 1;
  const r = await moGoiTep(new Blob([h]));
  assert.deepEqual(r.hong, ['Giờ thăm bé.jpg']);
  assert.deepEqual(r.tep.map((t) => t.id), ['t2', 't3']);
});

test('gói tệp: tên gói, nhắc chưa sao lưu, báo thiếu', () => {
  assert.equal(tenGoi(new Date(2026, 11, 10, 23, 5), 'pc'), 'ghichu-tep_2026-12-10_2305_pc.zip');
  assert.doesNotMatch(tenGoi(), /^ghichu_.*\.json$/, 'không được lẫn với file sao lưu hằng ngày');
  assert.deepEqual(tepChuaSaoLuu(['t1', 't2'], ['t1']), ['t2']);
  assert.deepEqual(tepThieu(['t1', 't2'], ['t2']), ['t1']);
});
