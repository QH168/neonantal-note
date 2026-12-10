// Mở ảnh và tệp đính kèm ngay trong app (tab Khoa, bác sĩ duyệt thư viện 10/12/2026).
// Word, Excel, CSV: đọc bằng Rust (rust/doc-tep/). PDF: src/lib/mo-pdf.js (pdfjs-dist). Ảnh, chữ: trình duyệt tự mở.
// Tất cả chỉ nạp khi bác sĩ mở tệp và chạy trên máy, không gửi tệp đi đâu.
export const TEP_TOI_DA = 20 * 1024 * 1024;
/** Dùng cho ô chọn tệp. */
export const NHAN_TEP = 'image/*,.pdf,.docx,.xlsx,.xls,.csv,.txt';

const LOAI = { pdf: 'pdf', docx: 'word', xlsx: 'bang', xls: 'bang', csv: 'bang', txt: 'chu' };
export const duoiTep = (ten) => /\.([a-z0-9]+)$/i.exec(String(ten ?? ''))?.[1].toLowerCase() ?? '';

/** 'anh' | 'pdf' | 'word' | 'bang' | 'chu', hoặc '' nếu app không mở được. SVG không nhận (có thể chứa mã). */
export function loaiTep(ten, kieu = '') {
  const l = LOAI[duoiTep(ten)];
  if (l) return l;
  return /^image\/(?!svg)/.test(kieu) ? 'anh' : '';
}

/** Câu báo vì sao không nhận tệp, hoặc null nếu nhận. */
export function loiTep({ name, type, size }) {
  if (duoiTep(name) === 'doc') return `${name}: lưu lại dạng .docx rồi thêm`;
  if (!loaiTep(name, type)) return `${name}: chưa mở được loại tệp này`;
  if (size > TEP_TOI_DA) return `${name}: quá 20 MB`;
  return null;
}

/** Ảnh lớn thu còn cạnh dài 2000px (vẫn đọc rõ chữ) để đỡ nặng máy và bản sao lưu. Chỉ chạy trong trình duyệt. */
export async function thuNhoAnh(f) {
  const b = await createImageBitmap(f);
  const k = Math.min(1, 2000 / Math.max(b.width, b.height));
  if (k === 1 && f.size < 800 * 1024) return f;
  const c = document.createElement('canvas');
  c.width = Math.round(b.width * k);
  c.height = Math.round(b.height * k);
  const g = c.getContext('2d');
  g.fillStyle = '#fff';
  g.fillRect(0, 0, c.width, c.height);
  g.drawImage(b, 0, 0, c.width, c.height);
  b.close?.();
  const o = await new Promise((xong) => c.toBlob(xong, 'image/jpeg', 0.85));
  return o && o.size < f.size ? o : f;
}

let nap;
/** Nạp phần Rust đọc Word, Excel. Lỗi thì lần mở sau nạp lại từ đầu. */
function napDocTep() {
  nap ??= (async () => {
    const m = await import('../../rust/pkg/doc_tep.js');
    const wasm = new URL('../../rust/pkg/doc_tep_bg.wasm', import.meta.url);
    const fs = globalThis.process?.getBuiltinModule?.('node:fs');
    if (fs) m.initSync({ module: fs.readFileSync(wasm) });
    else await m.default({ module_or_path: wasm });
    return m;
  })().catch((e) => { nap = undefined; throw e; });
  return nap;
}
const byteCua = async (blob) => new Uint8Array(await blob.arrayBuffer());

/** Word: { khoi, anh: [Blob | null] }. Xem rust/doc-tep/src/word.rs. anh null: loại ảnh trình duyệt không mở được. */
export async function docWord(blob) {
  const m = await napDocTep();
  const t = new m.TepWord(await byteCua(blob));
  try {
    const khoi = t.khoi();
    const anh = [];
    const gom = (ds) => ds.forEach((k) => {
      if (k.kieu === 'anh') {
        const loai = t.loai_anh(k.so);
        const d = loai ? t.anh(k.so) : [];
        anh[k.so] = d.length ? new Blob([d], { type: loai }) : null;
      } else if (k.kieu === 'bang') k.hang.forEach((h) => h.forEach((o) => gom(o.khoi)));
    });
    gom(khoi);
    return { khoi, anh };
  } finally {
    t.free();
  }
}

/** Excel, CSV: [{ ten, hang: [[chữ]], tongDong }]. */
export async function docBang(blob, ten) {
  const m = await napDocTep();
  return duoiTep(ten) === 'csv' ? m.doc_csv(await docChu(blob)) : m.doc_excel(await byteCua(blob));
}

/** Tệp chữ: tự nhận UTF-8 hoặc UTF-16. */
export async function docChu(blob) {
  const d = await byteCua(blob);
  const ma = d[0] === 0xff && d[1] === 0xfe ? 'utf-16le' : d[0] === 0xfe && d[1] === 0xff ? 'utf-16be' : 'utf-8';
  return new TextDecoder(ma).decode(d);
}
