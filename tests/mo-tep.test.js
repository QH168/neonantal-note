// Mở tệp đính kèm: Word, Excel, CSV đọc bằng Rust (rust/doc-tep/). tests/mau/ là tệp mẫu tự tạo, không có dữ liệu thật.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { loaiTep, loiTep, docWord, docBang, docChu } from '../src/lib/mo-tep.js';

const mau = (t) => new Blob([readFileSync(new URL('./mau/' + t, import.meta.url))]);

test('mở tệp: nhận đúng loại, từ chối loại không mở được', () => {
  assert.deepEqual(['a.PDF', 'b.docx', 'c.xls', 'd.txt', 'e'].map((t) => loaiTep(t)), ['pdf', 'word', 'bang', 'chu', '']);
  assert.equal(loaiTep('anh.heic', 'image/heic'), 'anh');
  assert.equal(loaiTep('x.svg', 'image/svg+xml'), '');
  assert.match(loiTep({ name: 'cu.doc', size: 1 }), /\.docx/);
  assert.match(loiTep({ name: 'a.exe', size: 1 }), /chưa mở được/);
  assert.match(loiTep({ name: 'a.pdf', size: 21 * 1024 * 1024 }), /20 MB/);
  assert.equal(loiTep({ name: 'a.pdf', size: 5 }), null);
});

test('mở tệp: Word và Excel thật', async () => {
  const w = await docWord(mau('qt.docx'));
  assert.equal(w.khoi[0].doan[0].chu, 'Quy trình bàn giao bé');
  const x = await docBang(mau('lich.xlsx'), 'lich.xlsx');
  assert.deepEqual(x, [{ ten: 'Lịch', hang: [['Ca', 'Giờ <b>', 'Người'], ['Sáng', '07:00', 'BS trực']], tongDong: 2 }]);
});

test('mở tệp: tệp hỏng báo lỗi bằng lời rồi vẫn mở được tệp sau', async () => {
  await assert.rejects(docWord(new Blob(['x'])), /Word/);
  await assert.rejects(docBang(new Blob(['x']), 'a.xlsx'), /Excel/);
  assert.equal((await docWord(mau('qt.docx'))).khoi.length, 1);
  assert.deepEqual((await docBang(new Blob(['a;b\n1;2']), 'a.csv'))[0].hang, [['a', 'b'], ['1', '2']]);
});

test('mở tệp: chữ UTF-16 của Windows đọc đúng dấu', async () => {
  assert.equal(await docChu(new Blob([Uint8Array.from([0xff, 0xfe]), Buffer.from('bé', 'utf16le')])), 'bé');
});
