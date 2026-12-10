// Luật cứng của dự án, kiểm bằng máy (harness). Lấy từ doi-agent/QUYET_DINH_DA_CHOT.md.
// Một luật bị vi phạm → npm test thất bại → GitHub Actions không đăng bản mới.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { docCheDo, laToi, tangLanMo, hienDongNhac, SO_LAN_NHAC } from '../src/lib/cai-dat.js';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..');
const read = (p) => readFileSync(join(ROOT, p), 'utf8');
const list = (dir) => readdirSync(join(ROOT, dir), { recursive: true })
  .map((f) => join(dir, String(f)).replaceAll('\\', '/'))
  .filter((f) => /\.(js|jsx|css|html)$/.test(f));
const SRC = list('src');

// Những chỗ đã biết đang lệch luật, chờ bác sĩ duyệt sửa (xem doi-agent/NHAT_KY.md mục "Chờ duyệt").
// Không thêm vào danh sách này nếu bác sĩ chưa đồng ý.
const DA_BIET = {
  ghiThang: [],   // 28/10/2026: đã xoá TaskDemo.jsx
  oNhapNho: []    // 28/10/2026: khung Tổng hợp y lệnh (.mono) đã lên 16px
};

test('luật 1: không có ô họ tên bệnh nhân', () => {
  const cam = /(hoTen|ho_ten|fullName|patientName|họ\s*(và\s*)?tên|ho\s*ten)/i;
  for (const f of SRC) assert.doesNotMatch(read(f), cam, `${f} có dấu hiệu ô họ tên`);
});

test('luật 2: không đổi tên cơ sở dữ liệu và khối db.version(1)', () => {
  const db = read('src/db.js');
  assert.match(db, /new Dexie\('ghichu-sosinh'\)/, 'tên CSDL phải là ghichu-sosinh');
  const v1 = /db\.version\(1\)\.stores\(\{([\s\S]*?)\}\);/.exec(db);
  assert.ok(v1, 'không tìm thấy khối db.version(1)');
  const bang = v1[1].replace(/\/\/.*$/gm, '').replace(/\s+/g, '');
  assert.equal(bang,
    "tasks:'id,date,zone,updatedAt',rooms:'id,order,updatedAt',exam_patients:'id,examDate,roomId,[examDate+roomId],updatedAt',patient_todos:'id,patientId,updatedAt',meta:'key'",
    'khối db.version(1) đã bị sửa — hãy thêm db.version(2) thay vì sửa version(1)');
});

test('luật 2b: có db.version(2) chứa abbrevs và DATA_TABLES có abbrevs', () => {
  // bác sĩ duyệt 28/10/2026 (v8 đợt 2 — viết tắt)
  const db = read('src/db.js');
  const v2 = /db\.version\(2\)\.stores\(\{([\s\S]*?)\}\);/.exec(db);
  assert.ok(v2, 'không tìm thấy khối db.version(2)');
  assert.match(v2[1], /abbrevs:\s*'id, key, updatedAt'/);
  assert.match(db, /DATA_TABLES = \[[^\]]*'abbrevs'[^\]]*\]/);
});

test('luật 2c: db.version(2) giữ nguyên chữ (chỉ abbrevs)', () => {
  const v2 = /db\.version\(2\)\.stores\(\{([\s\S]*?)\}\);/.exec(read('src/db.js'));
  assert.ok(v2, 'không tìm thấy khối db.version(2)');
  assert.equal(v2[1].replace(/\/\/.*$/gm, '').replace(/\s+/g, ''), "abbrevs:'id,key,updatedAt'");
  assert.match(v2[1], /abbrevs: 'id, key, updatedAt'/);
});

test('luật 2d: db.version(3) thêm gio_may (bác sĩ duyệt 25/11/2026), không .upgrade(), DATA_TABLES đủ 6 bảng gio_may ở cuối', () => {
  const db = read('src/db.js');
  const v3 = /db\.version\(3\)\.stores\(\{([\s\S]*?)\}\);/.exec(db);
  assert.ok(v3, 'không tìm thấy khối db.version(3)');
  assert.equal(v3[1].replace(/\/\/.*$/gm, '').replace(/\s+/g, ''), "gio_may:'id,date,updatedAt'");
  assert.deepEqual((db.match(/^db\.version\((\d+)\)/gm) || []).map((s) => s.replace(/\D/g, '')), ['1', '2', '3', '4'], 'đúng bốn khối version, theo thứ tự');
  assert.doesNotMatch(db.replace(/\/\/.*$/gm, ''), /\.upgrade\(/, 'không chuyển đổi dữ liệu cũ');
  assert.match(db, /Bác sĩ duyệt 25\/11\/2026 \(tab Giờ đợt 1\)/);
  const bang = /export const DATA_TABLES = \[([^\]]*)\]/.exec(db)[1].split(',').map((s) => s.trim().replace(/'/g, ''));
  assert.deepEqual(bang, ['tasks', 'rooms', 'exam_patients', 'patient_todos', 'abbrevs', 'gio_may', 'quy_dinh']); // quy_dinh: tab Rule, bác sĩ duyệt 11/12/2026
  const v4 = /db\.version\(4\)\.stores\(\{([\s\S]*?)\}\);/.exec(db);
  assert.equal(v4[1].replace(/\/\/.*$/gm, '').replace(/\s+/g, ''), "quy_dinh:'id,updatedAt',tep_dinh_kem:'id,updatedAt'");
});

test('luật 2e: ba hàm chép bé sang ngày mới (copyPatientsFrom, chepMotBe, chepPhongSangHomNay) không mang gioNhap/gioKham', () => {
  const src = read('src/lib/actions.js');
  for (const ten of ['copyPatientsFrom', 'chepMotBe', 'chepPhongSangHomNay']) {
    const f = new RegExp('export async function ' + ten + '[\\s\\S]*?\\r?\\n}\\r?\\n').exec(src);
    assert.ok(f, 'không thấy hàm ' + ten);
    assert.doesNotMatch(f[0], /gioNhap|gioKham/, ten + ' không được mang giờ sang ngày mới');
  }
});

test('luật 3: ô nhập trên iPhone ≥16px (Safari không tự phóng to)', () => {
  const css = read('src/App.css').replace(/\/\*[\s\S]*?\*\//g, '');
  const oNhap = /(^|[\s,>.])(input|select|textarea)\b|\.(input|select|bare-input|textarea|mono)\b/;
  const loi = [];
  for (const m of css.matchAll(/([^{}]+)\{([^}]*)\}/g)) {
    const sel = m[1].trim();
    const fs = /font-size:\s*(\d+(?:\.\d+)?)px/.exec(m[2]);
    if (!fs || +fs[1] >= 16) continue;
    for (const s of sel.split(',')) {
      const last = s.trim().split(/\s+/).pop(); // phần tử cuối của bộ chọn là phần tử được tô
      if (!oNhap.test(' ' + last)) continue;
      if (DA_BIET.oNhapNho.some((k) => last.includes(k))) continue;
      loi.push(`${s.trim()} = ${fs[1]}px`);
    }
  }
  assert.deepEqual(loi, [], 'ô nhập nhỏ hơn 16px: ' + loi.join('; '));
});

test('luật 4: màn hình không ghi thẳng vào cơ sở dữ liệu (phải qua src/lib/actions.js)', () => {
  const loi = [];
  for (const f of SRC.filter((x) => x.startsWith('src/components/') || x === 'src/App.jsx')) {
    if (DA_BIET.ghiThang.includes(f)) continue;
    const s = read(f);
    if (/import\s*\{[^}]*\b(addRow|updateRow|softDelete)\b[^}]*\}\s*from\s*['"][^'"]*db\.js['"]/.test(s)) loi.push(f + ': import hàm ghi từ db.js');
    if (/\bdb\.\w+\.(add|put|update|delete|bulkPut|bulkAdd|bulkDelete|clear)\(/.test(s)) loi.push(f + ': gọi db.<bảng>.<ghi>()');
  }
  assert.deepEqual(loi, [], loi.join('\n'));
});

test('luật 5: không thêm thư viện mới khi chưa được duyệt', () => {
  const pkg = JSON.parse(read('package.json'));
  assert.deepEqual(Object.keys(pkg.dependencies || {}).sort(), ['dexie', 'dexie-react-hooks', 'pdfjs-dist', 'react', 'react-dom']); // pdfjs-dist: bác sĩ duyệt 10/12/2026
  assert.deepEqual(Object.keys(pkg.devDependencies || {}).sort(), ['@vitejs/plugin-react', 'vite', 'vite-plugin-pwa']);
});

test('luật 6: không hiện "còn bao nhiêu ngày đến 40w"', () => {
  for (const f of SRC) assert.doesNotMatch(read(f), /đến\s*40\s*w|to40|den40/i, f);
});

test('luật 7: khu vực, mức ưu tiên, định dạng sao lưu giữ đúng như đã chốt', () => {
  // bác sĩ duyệt 28/10/2026: khu mới; 'BM' thành khu cũ, chỉ hiện khi còn việc cũ
  assert.match(read('src/db.js'), /ZONES = \['NICU', 'CT', 'KAN', 'PS', 'PM', 'Ngoại Trú', 'DV', 'HP', 'HS'\]/);
  assert.match(read('src/db.js'), /LEGACY_ZONES = \['BM', 'PS-PM'\]/);
  // 22/11/2026 (bác sĩ duyệt): PS-PM tách thành PS và PM (PS-PM thành khu cũ, giống BM); 9 nhãn: thêm VIP, G, ST, MT (MT là biểu tượng máy tính)
  // 28/10/2026: 5 nhãn đầu
  assert.match(read('src/lib/viec.js'), /TAGS = \['NV', 'BM', 'CK', 'HC', 'XN', 'VIP', 'G', 'ST', 'MT'\]/);
  const ui = read('src/components/ui.jsx');
  assert.match(ui, /PRI_NAME = \{ 1: 'đỏ', 2: 'vàng', 3: 'xanh lá', 4: 'xanh dương', 5: 'NV' \}/);
  assert.match(read('src/lib/actions.js'), /urgency: \(t\.urgency % 5\) \+ 1/, 'vòng đổi mức 1→2→3→4→NV→1');
  assert.match(read('src/lib/merge.js'), /BACKUP_FORMAT = 'ghichu-sosinh-backup'/);
});

test('luật 8: app không gửi dữ liệu ra mạng', () => {
  const mang = /\bfetch\(|XMLHttpRequest|sendBeacon|new WebSocket/;
  for (const f of SRC) assert.doesNotMatch(read(f), mang, `${f} có lệnh gửi mạng`);
});

test('luật 9: đường dẫn app lấy từ BASE_PATH (giữ nguyên link GitHub Pages)', () => {
  const v = read('vite.config.js');
  assert.match(v, /process\.env\.BASE_PATH/);
  assert.match(v, /start_url: base/);
});

test('luật 10: bảng dưới (Sheet) vẽ thẳng vào body để luôn phủ trên cùng trên iPhone (bác sĩ báo lỗi 29/10/2026)', () => {
  const ui = read('src/components/ui.jsx');
  assert.match(ui, /import \{ createPortal \} from 'react-dom'/);
  assert.match(ui, /createPortal\([\s\S]*?document\.body\s*\)/);
});

// ===== v9 đợt 9.1: token, đầu trang 3 nút, cài đặt giao diện =====
test('v9.1: chế độ giao diện — giá trị cũ light/dark vẫn đọc đúng, chưa có hoặc lạ thì Theo máy', () => {
  assert.equal(docCheDo('light'), 'light');
  assert.equal(docCheDo('dark'), 'dark');
  assert.equal(docCheDo('auto'), 'auto');
  for (const x of [null, undefined, '', 'Dark', 'tối', 'true', 0, {}]) assert.equal(docCheDo(x), 'auto', String(x));
  // Sáng/Tối không phụ thuộc máy; Theo máy đi theo máy
  assert.equal(laToi('light', true), false);
  assert.equal(laToi('dark', false), true);
  assert.equal(laToi('auto', true), true);
  assert.equal(laToi('auto', false), false);
  assert.equal(laToi('auto', undefined), false);
});

test('v9.1: dòng nhắc cử chỉ — 3 lần mở đầu hoặc khi danh sách của ngày trống', () => {
  assert.equal(tangLanMo(null), 1);
  assert.equal(tangLanMo('abc'), 1);
  assert.equal(tangLanMo('-5'), 1);
  assert.equal(tangLanMo('1'), 2);
  assert.equal(tangLanMo('3'), 4);
  assert.equal(tangLanMo('99999'), 1000); // chặn số quá lớn
  for (const n of [1, 2, 3]) assert.equal(hienDongNhac(n, 5), true, `lần mở thứ ${n}`);
  assert.equal(hienDongNhac(4, 5), false, 'lần mở thứ 4, có việc: ẩn');
  assert.equal(hienDongNhac(40, 1), false);
  assert.equal(hienDongNhac(4, 0), true, 'danh sách trống: hiện');
  assert.equal(SO_LAN_NHAC, 3);
});

test('v9.1: src/lib/cai-dat.js là hàm thuần (không dùng window/document/localStorage)', () => {
  const s = read('src/lib/cai-dat.js').replace(/\/\*[\s\S]*?\*\//g, '').replace(/\/\/.*$/gm, '');
  assert.doesNotMatch(s, /\b(window|document|localStorage|sessionStorage|matchMedia|navigator)\b/);
});

// --- đọc biến màu trong App.css (cả bản sáng .th và tối .th.dark) ---
const bienMau = () => {
  const css = read('src/App.css').replace(/\/\*[\s\S]*?\*\//g, '');
  const out = { sang: {}, toi: {} };
  for (const m of css.matchAll(/^\.th(\.dark)?\{([^}]*)\}/gm)) {
    for (const v of m[2].matchAll(/(--[\w]+):([^;}]+)/g)) out[m[1] ? 'toi' : 'sang'][v[1]] = v[2].trim();
  }
  return out;
};
const sang = (hex) => {
  const c = [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255).map((v) => (v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4));
  return 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
};
const tuongPhan = (a, b) => { const [x, y] = [sang(a), sang(b)].sort((p, q) => q - p); return (x + 0.05) / (y + 0.05); };

test('v9.1: màu nhãn mới có cả bản sáng và tối, đúng bảng 16a, chữ trên nền ≥ 4,5:1; --p1…--p5 không đổi', () => {
  const V = bienMau();
  const dung = {
    sang: { NV: ['#F8D7D3', '#8C2A20'], BM: ['#F7E6B8', '#6E4E00'], CK: ['#D3EAF0', '#1B5566'], HC: ['#DDE3F6', '#2C3F86'], XN: ['#E8DDF3', '#573884'], VIP: ['#FBE0CC', '#8A4410'], G: ['#D5EBD7', '#2A6030'], ST: ['#F6D6E6', '#8A2A5C'], MT: ['#DCE3EA', '#33475A'] },
    toi: { NV: ['#4C2723', '#F5C4BD'], BM: ['#4A3B15', '#F0D88F'], CK: ['#173A44', '#A9D8E5'], HC: ['#232D52', '#BFCBF3'], XN: ['#34284A', '#D8C7EF'], VIP: ['#4D3220', '#F5CFAE'], G: ['#1F3A25', '#B6DFBB'], ST: ['#4A2438', '#F2BEDA'], MT: ['#26323D', '#C5D3E0'] }
  };
  for (const che of ['sang', 'toi']) {
    for (const [tag, [nen, chu]] of Object.entries(dung[che])) {
      assert.equal(V[che]['--t' + tag]?.toUpperCase(), nen, `${che} --t${tag}`);
      assert.equal(V[che]['--t' + tag + 'i']?.toUpperCase(), chu, `${che} --t${tag}i`);
      assert.ok(tuongPhan(nen, chu) >= 4.5, `${che} ${tag}: tương phản ${tuongPhan(nen, chu).toFixed(2)}`);
      // nút chọn nhãn khi tắt: chữ màu nhãn trên nền bề mặt (trắng / #17212B)
      const be = che === 'sang' ? V.sang['--surface'] : V.toi['--surface'];
      assert.ok(tuongPhan(be, chu) >= 4.5, `${che} ${tag}: nút tắt ${tuongPhan(be, chu).toFixed(2)}`);
    }
  }
  const p = { sang: ['#C62828', '#FFFFFF', '#C62828', '#F2B90F', '#12202B', '#A67800', '#2E7D32', '#FFFFFF', '#2E7D32', '#1A3FA6', '#FFFFFF', '#1A3FA6', '#7B3FA0', '#FFFFFF', '#7B3FA0'],
    toi: ['#EF5350', '#1A0A0A', '#EF5350', '#F2B90F', '#12202B', '#F2B90F', '#4CAF50', '#0B1F0C', '#4CAF50', '#7C93FF', '#0A1240', '#7C93FF', '#C9A0E8', '#22102F', '#C9A0E8'] };
  for (const che of ['sang', 'toi']) {
    let i = 0;
    for (let n = 1; n <= 5; n++) for (const s of ['', 'i', 'e']) assert.equal(V[che][`--p${n}${s}`]?.toUpperCase(), p[che][i++], `${che} --p${n}${s} bị đổi`);
  }
  assert.equal(read('src/lib/viec.js').includes("TAG_COLOR = { NV: 1, BM: 2, CK: 3, HC: 4, XN: 5, VIP: 4, G: 3, ST: 2, MT: 1 }"), true);
  assert.match(read('src/components/ui.jsx'), /--t\$\{k\}i/, 'TagDot phải dùng biến màu nhãn mới');
});

test('v9.1: màu trạng thái (mục 1.3) có đủ cả sáng và tối; bản tối đạt tương phản chữ ≥4,5:1, biểu tượng ≥3:1', () => {
  const V = bienMau();
  const ten = ['okBg', 'okInk', 'swR', 'swR2', 'swL', 'swL2', 'delInk', 'delBg', 'doneLine', 'doneInk', 'noteBg', 'noteInk', 'noteLine', 'rangeBg', 'rangeEnd', 'rangeLine', 'rangeInk', 'chipZero'];
  for (const k of ten) for (const che of ['sang', 'toi']) assert.match(V[che]['--' + k] || '', /^#[0-9A-Fa-f]{6}$/, `${che} --${k}`);
  for (const [k, v] of Object.entries({ okBg: '#C8E6C9', okInk: '#2E7D32', swR: '#C8E6C9', swR2: '#A5D6A7', swL: '#F6D5D2', swL2: '#EFB8B2', delInk: '#A8473D', delBg: '#FBEAE8', doneLine: '#2E7D32', doneInk: '#1B5E20', noteBg: '#FBF3DF', noteInk: '#6E4E00', noteLine: '#E4C98A', rangeBg: '#EEF6FC', rangeEnd: '#CFE6F7', rangeLine: '#5BA8DA', rangeInk: '#075985', chipZero: '#6B7F91' })) {
    assert.equal(V.sang['--' + k].toUpperCase(), v, 'sáng --' + k);
  }
  for (const [k, v] of Object.entries({ okBg: '#A5D6A7', okInk: '#0B2410', swR: '#2F5A34', swL: '#5A2C28', delInk: '#F5C4BD', delBg: '#4C2723', doneLine: '#A5D6A7', doneInk: '#A5D6A7', noteBg: '#3A2F14', noteInk: '#F0D88F' })) {
    assert.equal(V.toi['--' + k].toUpperCase(), v, 'tối --' + k);
  }
  const T = V.toi;
  const chu = [['okInk/okBg', 'okInk', 'okBg', 3], ['delInk/delBg', 'delInk', 'delBg', 4.5], ['delInk/surface', 'delInk', 'surface', 4.5],
    ['doneInk/surface', 'doneInk', 'surface', 4.5], ['doneLine/surface', 'doneLine', 'surface', 3], ['noteInk/noteBg', 'noteInk', 'noteBg', 4.5],
    ['rangeInk/rangeEnd', 'rangeInk', 'rangeEnd', 4.5], ['rangeInk/rangeBg', 'rangeInk', 'rangeBg', 4.5], ['rangeLine/rangeEnd', 'rangeLine', 'rangeEnd', 3], ['rangeLine/surface', 'rangeLine', 'surface', 3],
    ['chipZero/surface', 'chipZero', 'surface', 4.5], ['chipZero/bg', 'chipZero', 'bg', 4.5]];
  for (const [ten2, a, b, min] of chu) {
    const r = tuongPhan(T['--' + a], T['--' + b]);
    assert.ok(r >= min, `tối ${ten2}: ${r.toFixed(2)} < ${min}`);
  }
});

test('v9.1: đầu trang chỉ còn nút /a, đám mây, lịch — bỏ nút sáng/tối; tên bảng và nhãn nút đúng', () => {
  const app = read('src/App.jsx');
  assert.doesNotMatch(app, /Chuyển sang giao diện/);
  assert.doesNotMatch(app, /\b(Sun|Moon)\b/);
  assert.match(app, /aria-label=\{'Sao lưu và cài đặt'/);
  assert.match(app, /<Sheet label="Sao lưu và cài đặt"/);
  assert.match(app, /useGiaoDien\(\)/);
  assert.match(read('src/components/BackupPanel.jsx'), /title="Sao lưu và cài đặt"/);
  // chế độ giao diện chỉ ở localStorage, không vào CSDL
  assert.doesNotMatch(read('src/hooks.js'), /db\.meta\.(put|add)|updateRow\('meta'/);
  assert.match(read('src/hooks.js'), /localStorage\.setItem\(KHOA_CHE_DO/);
});

test('v9.1: iPhone không còn cỡ chữ 12,5 / 13,5 / 14 / 18 (thang 5 bậc); PC giữ cỡ cũ', () => {
  const css = read('src/App.css').replace(/\/\*[\s\S]*?\*\//g, '');
  const loi = [];
  for (const m of css.matchAll(/([^{}]+)\{([^}]*)\}/g)) {
    const sel = m[1].trim();
    if (!sel.includes(':is(.phone-app,.sheet-ph)')) continue;
    const fs = /font-size:\s*(\d+(?:\.\d+)?)px/.exec(m[2]);
    if (fs && [12.5, 13.5, 14, 18].includes(+fs[1])) loi.push(`${sel} = ${fs[1]}px`);
  }
  assert.deepEqual(loi, [], loi.join('; '));
  assert.match(css, /\.task-note\{font-size:12\.5px/, 'PC giữ cỡ chữ cũ của ghi chú');
});

// ===== v9 đợt 9.3: ô thêm việc 1 dòng, viết tắt, thư viện =====
test('v9.3: cách tính bàn phím (visualViewport) chỉ có một chỗ, dùng chung cho Sheet, thanh thêm việc và thanh Hoàn tác', () => {
  const hooks = read('src/hooks.js');
  assert.match(hooks, /export function khungBanPhim\(/);
  assert.match(hooks, /export function theoDoiBanPhim\(/);
  assert.match(hooks, /export function useBanPhim\(/);
  assert.match(read('src/components/ui.jsx'), /theoDoiBanPhim\(/);
  assert.match(read('src/components/Tasks.jsx'), /useBanPhim\(/);
  assert.match(read('src/components/HoanTac.jsx'), /useBanPhim\(/);
  // không ai khác tự nghe visualViewport
  for (const f of SRC.filter((x) => /\.jsx?$/.test(x) && x !== 'src/hooks.js')) {
    assert.doesNotMatch(read(f).replace(/\/\*[\s\S]*?\*\//g, '').replace(/\/\/.*$/gm, ''), /visualViewport/, f + ' tự tính bàn phím, phải dùng hooks.js');
  }
});

test('v9.3: viết tắt — thanh "Đã đổi … thành …" giữ 6 giây, bỏ chữ "Gợi ý (chạm để chèn):", nút không làm mất bàn phím', () => {
  const vt = read('src/components/VietTat.jsx');
  assert.match(vt, /THOI_GIAN_BAO = 6000/);
  assert.doesNotMatch(vt, /Gợi ý \(chạm để chèn\)/);
  assert.match(vt, /Đã đổi \/\{bao\.key\} thành \{bao\.ketQua\.noiDung\}/);
  // nút gợi ý và Hoàn tác đều có preventDefault ở pointerdown và mousedown
  assert.equal((vt.match(/onPointerDown=\{giuFocus\} onMouseDown=\{giuFocus\}/g) || []).length, 2);
  // thanh dùng màu --undo*, không còn hộp sáng chói của --badge / --vtAct
  const css = read('src/App.css').replace(/\/\*[\s\S]*?\*\//g, '');
  const toast = /\.vt-toast\{([^}]*)\}/.exec(css)[1];
  assert.match(toast, /var\(--undoBg\)/);
  assert.match(toast, /var\(--undoInk\)/);
  assert.doesNotMatch(toast, /--badge/);
  assert.match(/\.vt-undo\{([^}]*)\}/.exec(css)[1], /var\(--undoAct\)/);
});

test('v9.3: ô thêm việc iPhone — nút "+" aria-label "Thêm việc", nhãn ô giữ nguyên, không còn nút chữ / chữ "Nhãn (chọn được nhiều)" / ô chọn khu ở thanh dưới', () => {
  const t = read('src/components/Tasks.jsx');
  assert.match(t, /aria-label="Thêm việc"/);
  assert.match(t, /Nội dung công việc/);
  assert.doesNotMatch(t, /Nhãn \(chọn được nhiều\)/);
  assert.match(t, /khiRoiOThemViec\(/); // luật thu lại là hàm thuần trong src/lib/viec.js
  assert.match(t, /chuanTenViec\(vt\.chot\(draftRef\.current\)\)/); // v9.4: thay chữ tắt ở cuối rồi mới cắt khoảng trắng; không tạo việc rỗng, không thêm trùng khi bấm liền
  assert.doesNotMatch(read('src/lib/viec.js'), /from ['"]react['"]|document\.|window\./);
});

test('v9.3: thư viện viết tắt — không còn bút chì; dòng mở sửa bằng chạm 2 lần / Enter; PencilIcon đã xoá', () => {
  const tv = read('src/components/ThuVien.jsx');
  assert.doesNotMatch(tv, /PencilIcon/);
  assert.match(tv, /boDemCham\(c\.mocs, 2\)/);
  assert.match(tv, /aria-label=\{'Sửa \/' \+ m\.key\}/);
  assert.match(tv, /aria-label="Thêm vào thư viện"/);
  assert.match(tv, /placeholder="Tìm theo chữ viết tắt hoặc nội dung"/);
  assert.match(tv, /Chạm 2 lần vào dòng để sửa\. Vuốt trái quá 1\/3 rồi thả để xoá, có hoàn tác\./);
  for (const f of SRC) assert.doesNotMatch(read(f), /PencilIcon/, f + ' còn PencilIcon');
});

// ===== v9 đợt 9.4: Khám =====
test('v9.4: dòng bé là SwipeRow chỉ vuốt phải; nút "+" nằm ngoài nút thu gọn; không còn ô vuông, ô gạch đứt, mũi tên', () => {
  const ex = read('src/components/Exam.jsx');
  const ui = read('src/components/ui.jsx');
  const css = read('src/App.css').replace(/\/\*[\s\S]*?\*\//g, '');
  assert.doesNotMatch(ex, /CheckBtn/);
  assert.doesNotMatch(ui, /CheckBtn/);
  for (const k of ['chk', 'add-dashed', 'mini-box', 'done-text']) assert.doesNotMatch(css, new RegExp('\\.' + k + '\\b'), 'CSS còn .' + k);
  const dong = /function PatientRow[\s\S]*?\r?\n}\r?\n/.exec(ex)[0];
  assert.match(dong, /<SwipeRow/);
  assert.doesNotMatch(dong, /onDelete/, 'dòng bé không được truyền onDelete (không vuốt trái, không nút xoá)');
  assert.doesNotMatch(dong, /<Chevron/);
  assert.match(dong, /setPatientDone\(p, true\)/);
  assert.match(ui, /typeof onDelete === 'function'/); // không onDelete thì không nút thùng rác
  assert.match(ex, /aria-label=\{'Thêm bé vào ' \+ r\.name\}/);
  const nutGon = /<button type="button" className="group-btn"[\s\S]*?<\/button>/.exec(ex)[0];
  assert.doesNotMatch(nutGon, /room-add/, 'nút "+" không được lồng trong nút thu gọn');
  assert.match(ex, /if \(!dangMo\) onToggle\(r\.id\)/); // phòng thu gọn: mở rồi mới thêm
});

test('v9.4: chi tiết bé — mã giường ở tiêu đề, ba ô, tính tuổi chỉ khi bấm, xoá vẫn hỏi, nút đóng chung một đường', () => {
  const ex = read('src/components/Exam.jsx');
  assert.match(ex, /<label htmlFor="be-ma" className="sr-only">Mã \/ giường<\/label>/);
  assert.match(ex, /aria-label="Đóng chi tiết" onClose=\{dong\}/);
  assert.match(ex, /className="btn primary big sheet-done" onClose=\{dong\}>Xong</);
  assert.match(ex, /const dong = \(\) => \{ flush\(\); onClose\(\); \}/);
  assert.match(ex, /ten: 'Tuổi thai lúc sinh'/);
  assert.match(ex, /aria-label="Thêm việc của bé"/);
  assert.match(ex, /nutDanhDau="Hoàn tất khám" nutBo="Bỏ đánh dấu đã khám"/);
  assert.match(ex, /window\.confirm\(`Xoá \$\{f\.code \|\| 'bệnh nhân này'\} khỏi danh sách hôm nay\?`\)/);
  assert.equal((ex.match(/calcAge\(/g) || []).length, 1, 'calcAge chỉ được gọi ở một chỗ: khi bấm nút');
  assert.match(ex, /onClick=\{\(\) => setCalc\(calcAge\(f\)\)\}/);
  assert.match(ex, /if \(k === 'dob' \|\| k === 'ga'\) setCalc\(null\)/);
  assert.doesNotMatch(ex, /họ\s*tên/i);
});

test('v9.4: lưu việc thay chữ tắt ở cuối (bấm + hoặc Enter): ô thêm việc iPhone/PC và ô thêm việc của bé; nút đổi tên', () => {
  assert.match(read('src/components/Tasks.jsx'), /chuanTenViec\(vt\.chot\(draftRef\.current\)\)/);
  assert.match(read('src/components/Exam.jsx'), /chuanTenViec\(vtTodo\.chot\(todoRef\.current\)\)/);
  assert.match(read('src/components/VietTat.jsx'), /const chot = \(text\) => moRongKhiGui\(text, map\)/);
  const app = read('src/App.jsx');
  assert.equal((app.match(/>Tổng hợp y lệnh</g) || []).length, 2);
  assert.doesNotMatch(app, />Tổng hợp</);
  assert.match(read('src/components/Exam.jsx'), />Soạn lại</);
  assert.doesNotMatch(read('src/components/Exam.jsx'), /Soạn lại từ danh sách/);
});

// ===== v9 đợt 9.5: lịch mới, xem lại ngày trước (chỉ xem), tổng hợp nhiều ngày =====
const boChuThich = (s) => s.replace(/\/\*[\s\S]*?\*\//g, '').replace(/^\s*\/\/.*$/gm, '');

test('v9.5: trang xem ngày trước CHỈ XEM — chỉ các thao tác chép sang hôm nay (copyPatientsFrom, 22/11: chepPhongSangHomNay + hoanTacChepPhong), không dùng PatientDetail/useTuLuu, không ô nhập, không vuốt', () => {
  const raw = read('src/components/KhamNgayTruoc.jsx');
  const s = boChuThich(raw);
  const nhap = [...s.matchAll(/import\s*\{([^}]*)\}\s*from\s*'([^']+)'/g)];
  const tuActions = nhap.filter((m) => /actions\.js$/.test(m[2])).flatMap((m) => m[1].split(',').map((x) => x.trim()).filter(Boolean));
  assert.deepEqual(tuActions, ['copyPatientsFrom', 'chepPhongSangHomNay', 'hoanTacChepPhong'], 'chỉ được import 3 hàm chép sang hôm nay từ actions.js');
  assert.doesNotMatch(s, /\b(PatientDetail|useTuLuu|RoomManager|RoomList|PatientRow|TodoRow|SwipeRow|PlusIcon)\b/);
  assert.doesNotMatch(s, /<(input|textarea|select)\b/i, 'chi tiết chỉ xem không có ô nhập');
  assert.doesNotMatch(s, /\b(onDelete|onDone|updatePatient|setPatientDone|addPatient|removePatient|toggleTodo|addTodo)\b/);
  assert.doesNotMatch(s, /\bdb\./);
  assert.equal((s.match(/copyPatientsFrom\(/g) || []).length, 1);
  assert.match(s, /copyPatientsFrom\(iso, today\)/);
  // tuổi tính theo NGÀY ĐÓ của chính dòng, không bao giờ theo hôm nay
  // v9.6: tuoiCuaDong (không phải calcAge) — bé ghi sau nửa đêm có examDate lùi một ngày, tính theo examDate sẽ ra ~364 ngày
  assert.doesNotMatch(s, /\bcalcAge\(/, 'KhamNgayTruoc không được gọi calcAge trực tiếp');
  assert.equal((s.match(/tuoiCuaDong\(/g) || []).length, 2);
  assert.equal((s.match(/tuoiCuaDong\(p, parseIso\(p\.examDate\)\)/g) || []).length, 2);
  assert.doesNotMatch(s, /new Date\(|Date\.now\(|todayIso\(/);
  assert.match(s, /now: parseIso\(iso\), ngayTruoc: true/);
  // bé đang xem ở ngày trước là state riêng của trang này, không dùng selPid của App
  assert.match(s, /const \[selPid, setSelPid\] = useState\(null\)/);
  const app = read('src/App.jsx');
  assert.match(app, /<KhamNgayTruoc key=\{ngayTruoc\}/);
  assert.match(app, /setNgayTruoc\(null\);? \}, \[homNay\]\)/, 'qua ngày mới thì về hôm nay');
  assert.match(app, /setSelPid\(null\); setSumOpen\(false\); setNgayTruoc\(iso\)/);
});

test('v9.5: lịch chỉ đọc dữ liệu; mỗi cách xếp ở tổng hợp nhiều ngày giữ bản sửa riêng; tuổi tính theo từng dòng', () => {
  const s = boChuThich(read('src/components/Lich.jsx'));
  assert.doesNotMatch(s, /from '\.\.\/lib\/actions\.js'/);
  assert.doesNotMatch(s, /\bdb\./);
  assert.match(s, /useBeKhoang\(/);
  assert.match(s, /useDaKhamThang\(/);
  assert.match(s, /const text = sua\[cach\] \?\? kq\.text/);
  assert.match(s, /setSua\(\(s\) => \(\{ \.\.\.s, \[cach\]: null \}\)\)/, '"Soạn lại" chỉ làm lại cách đang xem');
  assert.match(s, /useVietTat\(text, doiText\)/, 'ô sửa tổng hợp có viết tắt');
  assert.match(s, /Cùng mã giường ở các ngày khác nhau có thể là bé khác\. App ghép theo phòng và mã, hãy kiểm tra trước khi gửi\./);
  const tong = boChuThich(read('src/lib/tong-hop.js'));
  assert.match(tong, /tuoiCuaDong\(p, parseIso\(p\.examDate\)\)/); // v9.6: tuoiCuaDong = calcAge theo ngayTinhTuoi(p) (bé sinh sau nửa đêm)
  assert.doesNotMatch(tong, /new Date\(|todayIso\(/);
});

test('v9.5: khung lịch — ô tròn 40px, ô chạm cao 58px, nút ≥44px, ngày tương lai không chọn được; lịch Việc dùng hàm của lich.js', () => {
  const css = read('src/App.css').replace(/\/\*[\s\S]*?\*\//g, '');
  const khoi = (sel) => new RegExp('(?:^|\\})' + sel.replace(/[.]/g, '\\.') + '\\{([^}]*)\\}', 'm').exec(css)?.[1] || '';
  assert.match(khoi('.lich-o'), /width:40px;height:40px/);
  assert.match(khoi('.lich-o'), /border-radius:50%/);
  assert.match(khoi('.lich-cell'), /height:58px/);
  assert.match(khoi('.lich-nut'), /width:44px;height:44px/);
  assert.match(khoi('.dai-nut'), /height:44px/);
  const lich = boChuThich(read('src/components/Lich.jsx'));
  assert.match(lich, /disabled=\{xa\}/);
  assert.match(lich, /khoaTuongLai && c\.iso > today/);
  const t = boChuThich(read('src/components/Tasks.jsx'));
  assert.match(t, /demViecChuaXong\(tasks\)/);
  assert.match(t, /ngaySotGanNhat\(tasks, today\)/);
  assert.doesNotMatch(t, /export function Calendar\b/, 'lịch cũ đã thay bằng LichViec');
});

test('v9.5: màu mới của lịch và dải ngày trước có đủ sáng/tối, bản tối đạt tương phản chữ ≥4,5:1, biểu tượng ≥3:1', () => {
  const V = bienMau();
  for (const che of ['sang', 'toi']) assert.match(V[che]['--lichXa'] || '', /^#[0-9A-Fa-f]{6}$/, `${che} --lichXa`);
  const kiem = [
    // chữ ≥ 4,5
    ['ink/rangeBg', 'ink', 'rangeBg', 4.5], ['tNVi/surface', 'tNVi', 'surface', 4.5], ['tNVi/rangeBg', 'tNVi', 'rangeBg', 4.5],
    ['rangeInk/rangeEnd', 'rangeInk', 'rangeEnd', 4.5], ['tintInk/rangeBg', 'tintInk', 'rangeBg', 4.5], ['tintInk/surface', 'tintInk', 'surface', 4.5],
    ['tintInk/tint', 'tintInk', 'tint', 4.5], ['tBMi/tBM', 'tBMi', 'tBM', 4.5], ['accentInk/accent', 'accentInk', 'accent', 4.5],
    ['noteInk/noteBg', 'noteInk', 'noteBg', 4.5], ['muted/tint2', 'muted', 'tint2', 4.5], ['tintInk/tint2', 'tintInk', 'tint2', 4.5],
    ['ink/surface (nút "Về hôm nay" trên dải vàng)', 'ink', 'surface', 4.5],
    // biểu tượng / viền / chữ không bắt buộc ≥ 3
    ['rangeLine/surface', 'rangeLine', 'surface', 3], ['rangeLine/rangeEnd', 'rangeLine', 'rangeEnd', 3], ['accent/surface (vòng hôm nay)', 'accent', 'surface', 3],
    ['accent/rangeBg (vòng hôm nay trong dải)', 'accent', 'rangeBg', 3], ['lichXa/surface (ngày tương lai, chữ nhạt)', 'lichXa', 'surface', 3]
  ];
  for (const [ten, a, b, min] of kiem) {
    const r = tuongPhan(V.toi['--' + a], V.toi['--' + b]);
    assert.ok(r >= min, `tối ${ten}: ${r.toFixed(2)} < ${min}`);
  }
  // bản sáng: chữ trên nền khoảng ngày và dải vàng (màu canvas đã duyệt)
  for (const [a, b] of [['ink', 'rangeBg'], ['rangeInk', 'rangeEnd'], ['tintInk', 'rangeBg'], ['tNVi', 'rangeBg'], ['noteInk', 'noteBg'], ['tBMi', 'tBM'], ['tintInk', 'tint']]) {
    assert.ok(tuongPhan(V.sang['--' + a], V.sang['--' + b]) >= 4.5, `sáng ${a}/${b}`);
  }
});
// ===== v9 đợt 9.6: ngày làm việc, chế độ 2 ngày, giao tour =====
test('v9.6: App chờ mốc rồi mới vẽ, dùng homNay (không còn useToday), tuổi/tiêu đề y lệnh vẫn theo ngày lịch', () => {
  const app = boChuThich(read('src/App.jsx'));
  assert.doesNotMatch(app, /(const|let) today\b|useToday|todayIso/, 'App không còn biến today');
  assert.match(app, /useNgayLamViec\(mocPhut\)/);
  assert.match(app, /if \(!ngay\.sanSang\) return/);
  assert.match(app, /useAppData\(homNay\)/);
  // 2026-11-09: truyền roomsHomNay (có cả phòng đã xoá còn bé hôm nay) thay rooms; vẫn KHÔNG truyền now (ngày lịch mặc định)
  assert.match(app, /buildSummary\(\{ rooms: roomsHomNay, patients, todosByPid \}\)/, 'không đổi buildSummary mặc định (ngày lịch)');
  assert.doesNotMatch(read('src/hooks.js'), /export function useToday\b/);
  for (const f of SRC) assert.doesNotMatch(boChuThich(read(f)), /\buseToday\(/, f);
});

test('v9.6: Khám 2 ngày chỉ ghi qua chepMotBe và PatientDetail của dòng HÔM NAY; chi tiết bé chỉ có hôm qua là BeChiXem', () => {
  const s = boChuThich(read('src/components/KhamHaiNgay.jsx'));
  const nhap = [...s.matchAll(/import\s*\{([^}]*)\}\s*from\s*'([^']+)'/g)];
  const tuActions = nhap.filter((m) => /actions\.js$/.test(m[2])).flatMap((m) => m[1].split(',').map((x) => x.trim()).filter(Boolean));
  assert.deepEqual(tuActions, ['chepMotBe'], '23/11: nút máy tính dùng NutMayBe của Exam.jsx, KhamHaiNgay không tự ghi');
  assert.doesNotMatch(s, /\bdb\./);
  assert.match(s, /ph\.examDate === homNay/);
  assert.match(s, /<BeChiXem /);
  assert.match(s, /Ghép theo phòng và mã|aria-label="Khám, xem 2 ngày"/);
  assert.match(boChuThich(read('src/App.jsx')), /Ghép theo phòng và mã/);
});

test('v9.6: giao tour giữ bản sửa — đổi chip khi đã sửa chỉ báo, "Soạn lại" mới soạn lại', () => {
  const s = boChuThich(read('src/components/GiaoTour.jsx'));
  assert.match(s, /const text = sua \?\? kq\.text/);
  assert.match(s, /if \(sua !== null\) setChipDoi\(true\)/);
  assert.match(s, /const soanLai = \(\) => \{ setSua\(null\); setChipDoi\(false\)/);
  assert.match(s, /useVietTat\(text, doiText\)/);
});

test('v9.6: Dời việc đi qua useHoanTac và hoanTacDoiViec; KhamNgayTruoc dùng tuoiCuaDong', () => {
  const t = boChuThich(read('src/components/Tasks.jsx'));
  assert.match(t, /doiViecSangHomNay\(ids, homNay\)/);
  assert.match(t, /lam: \(\) => hoanTacDoiViec\(daDoi\)/);
  assert.match(t, /hoanTac\.hien\(/);
});

test('v9.6: màu của khung 2 ngày dùng token có cả sáng và tối, bản tối đạt tương phản chữ ≥4,5:1, biểu tượng ≥3:1', () => {
  const V = bienMau();
  const chu = [['noteInk/noteBg', 'noteInk', 'noteBg'], ['noteInk/surface', 'noteInk', 'surface'], ['tintInk/surface', 'tintInk', 'surface'],
    ['muted/surface', 'muted', 'surface'], ['muted/bg', 'muted', 'bg'], ['muted/noteBg', 'muted', 'noteBg'], ['accent/surface', 'accent', 'surface'],
    ['accentInk/accent', 'accentInk', 'accent'], ['tintInk/tint', 'tintInk', 'tint'], ['muted/surface2', 'muted', 'surface2']];
  for (const che of ['sang', 'toi']) {
    for (const [ten, a, b] of chu) assert.ok(tuongPhan(V[che]['--' + a], V[che]['--' + b]) >= 4.5, `${che} ${ten}`);
    assert.ok(tuongPhan(V[che]['--okInk'], V[che]['--okBg']) >= 3, `${che} tích xanh`);
  }
});
// ===== Phiếu 2026-11-09: xoá phòng khi hôm nay không còn bé =====
test('xoá phòng: giao diện luôn gọi removeRoom kèm homNay; danh sách hôm nay dùng roomsHomNay; phòng đã xoá không có nút "+"', () => {
  const ex = read('src/components/Exam.jsx');
  const app = read('src/App.jsx');
  const goi = ex.match(/await removeRoom\([^)]*\)/g) || [];
  assert.ok(goi.length > 0 && goi.every((g) => /await removeRoom\(r\.id, homNay\)/.test(g)), 'removeRoom phải kèm homNay: ' + goi.join(' | '));
  assert.match(ex, /khoiPhucRoom\(r\.id\)/); // Hoàn tác trả phòng về chỗ cũ
  assert.match(ex, /Chỉ xoá được phòng hôm nay không còn bé\./);
  assert.doesNotMatch(ex, /Chỉ xoá được phòng chưa có bệnh nhân nào/);
  assert.match(ex, /vì hôm nay còn \$\{nHom\} bé/);
  assert.match(ex, /bé ở các ngày trước vẫn xem được trong Lịch Khám, nhưng không chép sang hôm nay được nữa\./);
  const demRoomList = (app.match(/<RoomList rooms=\{roomsHomNay\}/g) || []).length;
  assert.equal(demRoomList, 2, 'RoomList (iPhone và PC) phải dùng roomsHomNay');
  const demManager = (app.match(/<RoomManager rooms=\{rooms\} roomUse=\{roomUse\} roomUsePast=\{roomUsePast\} homNay=\{homNay\} onClose=\{\(\) => setRoomEdit\(false\)\} \/>/g) || []).length;
  assert.equal(demManager, 2, 'RoomManager (iPhone và PC) phải nhận roomUsePast và homNay (ngày làm việc, không phải ngày lịch)');
  assert.match(ex, /\{!r\.daXoa && \(\s*<button type="button" className="room-add"/);
});

// ===== Phiếu 2026-11-09: tinh gọn nút ở iPhone, mức 2 (nút "…", "2 ngày", bỏ thanh tiến độ) =====
test('mức 2 iPhone: nút "…" có aria-expanded, bảng role="menu", dòng role="menuitem", đóng bằng Esc và trả focus về nút', () => {
  const mt = read('src/components/MenuThem.jsx');
  assert.match(mt, /aria-haspopup="menu"/);
  assert.match(mt, /aria-expanded=\{mo\}/);
  assert.match(mt, /aria-label=\{nhan\}/);
  assert.match(mt, /role="menu"/);
  assert.match(mt, /role="menuitem"/);
  assert.match(mt, /e\.key === 'Escape'/);
  assert.match(mt, /nutRef\.current\?\.focus\(/);
  const app = read('src/App.jsx');
  assert.match(app, /'Thêm: '/);
  assert.match(app, /\(nên sao lưu hôm nay\)/);
});

test('mức 2 iPhone: nút "2 ngày" có aria-pressed; PC vẫn dùng ExamActions; iPhone không còn thanh tiến độ, hàng gạt riêng, ExamActions, nút /a và đám mây ở đầu trang', () => {
  const app = read('src/App.jsx');
  const iPhone = app.slice(app.indexOf('// ===================== iPhone'));
  const pc = app.slice(app.indexOf('// ===================== PC'), app.indexOf('// ===================== iPhone'));
  assert.match(iPhone, /className="ph-2ngay" aria-pressed=\{haiNgay\} onClick=\{\(\) => doiPhamVi\(!haiNgay\)\}/);
  assert.match(pc, /<ExamActions /);
  assert.match(pc, /\{gat\}/);                       // PC giữ GatHaiNgay
  assert.match(pc, /className="bar"/);               // PC giữ thanh tiến độ
  assert.doesNotMatch(iPhone, /ExamActions|GatHaiNgay|\{gat\}|ph-gat|ph-tabs|className="bar|prog-text|\{vtBtn\}|\{backupBtn\}/);
  assert.match(iPhone, /<MenuThem /);
  assert.match(iPhone, /className="ph-vehn" onClick=\{goToday\}/); // tab Việc xem ngày khác: "Về hôm nay" thay nút "2 ngày"
});

test('mức 2 iPhone: MenuThem.jsx và phần CSS mới không có mã màu cứng (chỉ dùng biến của App.css)', () => {
  const mt = read('src/components/MenuThem.jsx');
  assert.doesNotMatch(mt, /#[0-9a-fA-F]{3,8}\b|rgba?\(|hsla?\(/);
  assert.doesNotMatch(mt, /style=\{\{[^}]*(color|background)/);
  const css = read('src/App.css');
  const a = css.indexOf('/* Đầu trang iPhone (phiếu 2026-11-09, mức 2');
  const b = css.indexOf('.ph-main{', a);
  assert.ok(a >= 0 && b > a, 'không thấy khối CSS mức 2');
  const khoi = css.slice(a, b);
  assert.doesNotMatch(khoi, /#[0-9a-fA-F]{3,8}\b|rgba?\(|hsla?\(/);
  assert.doesNotMatch(khoi, /gradient|animation|@keyframes|text-shadow/);
  // nút "…" 44px, nút "2 ngày" và "Về hôm nay" cao 52px, bảng rộng 304px
  assert.match(css, /\.ph-2ngay,\.ph-vehn\{[^}]*height:52px/);
  assert.match(css, /\.mt-bang\{[^}]*width:304px;max-width:calc\(100vw - 32px\)/);
  assert.match(css, /\.mt-it\{[^}]*min-height:52px/);
});

test('mức 2: ExamActions tách phần dùng chung cho bảng "…" (nhãn, dòng phụ, hàm chép), luật không trùng bé vẫn ở copyPatientsFrom', () => {
  const ex = read('src/components/Exam.jsx');
  assert.match(ex, /export function thongTinLayDanhSach/);
  assert.match(ex, /export async function chepDanhSach/);
  assert.match(ex, /Chép \$\{prev\.count\} bé, ghi chú và việc chưa xong\./); // 14/11/2026: chép cả ghi chú (bác sĩ duyệt)
  assert.match(ex, /await copyPatientsFrom\(prev\.date, today\)/);
  assert.match(ex, /const \{ none, label, hint \} = thongTinLayDanhSach\(prev, today\)/); // ExamActions (PC) dùng lại, nhãn và dòng phụ như cũ
  assert.match(ex, /Lấy danh sách ngày \$\{fmtDM\(prev\.date\)\}/);
});


// ===== Đợt 22/11 (phần A, D): bảng trượt và bàn phím iPhone; nút X ở thẻ Quản lý phòng =====
test('22/11 A: bàn phím chỉ mở khi phần bị che > 80px (không tính offsetTop một mình); đóng thì gỡ top/height, đưa trang về đỉnh', () => {
  const hooks = read('src/hooks.js').replace(/\/\*[\s\S]*?\*\//g, '').replace(/\/\/.*$/gm, '');
  assert.match(hooks, /che > 80/);
  assert.doesNotMatch(hooks, /offsetTop\s*>\s*0/, 'offsetTop > 0 một mình không được coi là bàn phím mở');
  assert.match(hooks, /export function veDinhTrang\(/);
  const ui = read('src/components/ui.jsx');
  assert.match(ui, /el\.style\.top = ''; el\.style\.bottom = ''; el\.style\.height = '';/, 'bàn phím đóng phải gỡ top/height của bảng');
  assert.match(ui, /bang\.scrollTop \+=/, 'ô đang gõ phải được cuộn vào vùng thấy của chính bảng');
  assert.doesNotMatch(ui.replace(/\/\*[\s\S]*?\*\//g, '').replace(/\/\/.*$/gm, ''), /scrollIntoView/, 'không dùng scrollIntoView trong Sheet (nó kéo cả trang phía sau)');
});

test('22/11 A: khoá cuộn trang phía sau đúng cách trên iOS (body position:fixed + trả lại vị trí); .sheet overscroll-behavior: contain', () => {
  const ui = read('src/components/ui.jsx');
  assert.match(ui, /s\.position = 'fixed'/);
  assert.match(ui, /window\.scrollTo\(0, k\.y\)/);
  assert.match(read('src/App.css'), /\.sheet\{overscroll-behavior:contain\}/);
});

test('22/11 D: thẻ Quản lý phòng có nút X 44px, aria-label "Đóng quản lý phòng", App truyền onClose tắt roomEdit (iPhone và PC)', () => {
  const ex = read('src/components/Exam.jsx');
  assert.match(ex, /aria-label="Đóng quản lý phòng" onClick=\{onClose\}/);
  assert.match(ex, /export function RoomManager\([^)]*onClose[^)]*\)/);
  const app = read('src/App.jsx');
  assert.equal((app.match(/<RoomManager [^>]*onClose=\{\(\) => setRoomEdit\(false\)\}/g) || []).length, 2, 'cả bản iPhone và PC');
});

// ===== Đợt 22/11 (phần B, C, E, G) =====
test('22/11 B: nhãn MT hiện bằng biểu tượng máy tính (không chữ "Đã nhập máy"); 9 nhãn có đủ biến màu sáng và tối', () => {
  const viec = read('src/lib/viec.js');
  assert.match(viec, /TAG_BIEU_TUONG = \{ MT: 'may-tinh' \}/);
  const ui = read('src/components/ui.jsx');
  assert.match(ui, /export const MayTinhIcon/);
  assert.match(ui, /TEN_BIEU_TUONG = \{ MT: 'Máy tính' \}/);
  assert.match(ui, /hinh \|\| tag/, 'TagDot vẽ hình thay chữ');
  assert.match(read('src/components/Tasks.jsx'), /hinh \|\| tag/, 'nút chọn nhãn vẽ hình thay chữ');
  // (23/11: chữ "Đã nhập máy" chỉ được ghi ở dòng công tắc CongTacMay trong bảng chi tiết, không trên nhãn/chip)
  for (const f of SRC.filter((x) => /\.jsx$/.test(x))) assert.doesNotMatch(read(f).replace(/export function CongTacMay[\s\S]*?\r?\n}\r?\n/, ''), /Đã nhập máy(?!\s*tính)/, f + ': không ghi chữ "Đã nhập máy" trên nhãn');
  const V = bienMau();
  for (const che of ['sang', 'toi']) for (const k of ['VIP', 'G', 'ST', 'MT']) {
    assert.ok(V[che]['--t' + k] && V[che]['--t' + k + 'i'], `${che} thiếu --t${k}`);
  }
  assert.match(read('src/App.css'), /\.task-form-ph \.pri-pick\.tag-hang,[^{]*\{[^}]*overflow-x:auto/, 'hàng 9 nhãn ở thanh thêm việc vuốt ngang, không tràn trang');
});

test('22/11 C: nút "đã nhập máy tính" trên dòng bé: aria-pressed, aria-label, gọi batTatDaNhapMay, nằm trước nhãn "Còn n việc", chỉ ở danh sách hôm nay', () => {
  const ex = read('src/components/Exam.jsx');
  assert.match(ex, /className="pat-may" aria-pressed=\{bat\}/);
  assert.match(ex, /'Đã nhập máy tính' : 'Chưa nhập máy tính'/);
  assert.match(ex, /setDaNhapMay\(p\.id, true\)/, '23/11: chạm 1 lần chỉ bật');
  assert.match(ex, /useChamMay\(/, '23/11: chạm 2 lần mở chi tiết (cơ chế chung)');
  assert.ok(ex.indexOf('<NutMayBe p={p}') < ex.indexOf('className="left-badge"'), 'nút máy tính bên trái nhãn Còn n việc');
  assert.doesNotMatch(read('src/components/KhamNgayTruoc.jsx'), /pat-may|batTatDaNhapMay|setDaNhapMay/, 'ngày trước chỉ xem');
  const css = read('src/App.css');
  assert.match(css, /\.pat-may\{[^}]*width:44px;height:44px/);
  assert.match(css, /\.pat-may\[aria-pressed="true"\]\{background:var\(--tint\);color:var\(--tintInk\)\}/);
});

test('22/11 E: ngày trước có nút "Chép sang hôm nay" cho từng phòng, hỏi xác nhận trong trang, gọi chepPhongSangHomNay, Hoàn tác gọi hoanTacChepPhong', () => {
  const nt = read('src/components/KhamNgayTruoc.jsx');
  assert.match(nt, /chepPhongSangHomNay\(r\.id, iso, today\)/);
  assert.match(nt, /hoanTacChepPhong\(kq\.ids\)/);
  assert.match(nt, /sang hôm nay, kèm ghi chú và mọi việc \(cả việc đã xong\)\?/);
  assert.doesNotMatch(nt.replace(/\/\/.*$/gm, ''), /window\.confirm|confirm\(/, 'hỏi trong trang, không dùng hộp thoại trình duyệt');
  assert.match(nt, /bé đã có hôm nay nên bỏ qua/);
  assert.match(nt, /phòng-?\s*cùng tên|phòng cùng tên/);
  assert.match(read('src/App.css'), /\.nt-chep-phong\{[^}]*min-height:44px[^}]*font-size:15px/);
});

test('22/11 G: thư viện viết tắt hiện /t có sẵn đầu danh sách (không sửa/xoá được) và chặn tạo key đã có sẵn', () => {
  const tv = read('src/components/ThuVien.jsx');
  assert.match(tv, /mucCoSan\(\)/);
  assert.match(tv, /laCoSan\(k\)/);
  assert.match(tv, /là viết tắt có sẵn/);
  assert.match(tv, /className="vt-hang co-san"/);
  assert.doesNotMatch(tv.slice(tv.indexOf('coSan.map'), tv.indexOf('hien.map')), /SwipeRow|onClick/, 'dòng có sẵn không có vuốt/chạm sửa');
});

test('22/11: không thêm màu cứng mới ngoài khai báo biến ở nhãn/nút mới (dùng biến màu có sẵn)', () => {
  const css = read('src/App.css');
  for (const sel of ['.pat-may', '.nt-chep-phong', '.vt-co-san', '.tag-ic']) {
    for (const m of css.matchAll(new RegExp('^' + sel.replace('.', '\\.') + '[^{]*\\{([^}]*)\\}', 'gm'))) assert.doesNotMatch(m[1], /#[0-9a-fA-F]{3,6}\b|rgb\(/, sel + ' dùng màu cứng');
  }
});

// ===== 23/11: nút máy tính ở chế độ 2 ngày; tổng hợp nhiều ngày bỏ dòng "Tuổi thai ghi là…" =====
test('23/11: chế độ 2 ngày có nút "đã nhập máy tính" trên thẻ có dòng HÔM NAY (không có ở thẻ chỉ hôm qua), cùng kiểu PatientRow', () => {
  const hn = read('src/components/KhamHaiNgay.jsx');
  assert.match(hn, /\{t\.homNay && \(\s*<NutMayBe p=\{t\.homNay\}/, 'chỉ thẻ có dòng HÔM NAY');
  assert.doesNotMatch(hn, /NutMayBe p=\{t\.homQua\}/, 'không bao giờ ghi vào dòng hôm qua');
  assert.match(read('src/components/Exam.jsx'), /'Đã nhập máy tính' : 'Chưa nhập máy tính'/);
  assert.match(read('src/App.css'), /\.hn-the \.pat-may\{/);
});

test('23/11: tổng hợp nhiều ngày không còn dòng "Tuổi thai ghi là…"', () => {
  assert.doesNotMatch(read('src/lib/tong-hop.js'), /Tuổi thai ghi là/);
});