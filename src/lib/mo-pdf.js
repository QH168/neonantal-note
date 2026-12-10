// Mở PDF ngay trong app bằng pdfjs-dist (bác sĩ duyệt 10/12/2026). Chỉ nạp khi mở PDF.
// Dùng bản "legacy" để iPhone cũ vẫn mở được.
let nap;
function napPdf() {
  nap ??= (async () => {
    const [pdf, tho] = await Promise.all([
      import('pdfjs-dist/legacy/build/pdf.min.mjs'),
      import('pdfjs-dist/legacy/build/pdf.worker.min.mjs?url')
    ]);
    pdf.GlobalWorkerOptions.workerSrc = tho.default;
    return pdf;
  })().catch((e) => { nap = undefined; throw e; });
  return nap;
}

/**
 * Mở một PDF. Trả { soTrang, tyLe, ve(so, canvas, rong), dong() }.
 * tyLe: chiều rộng / chiều cao của trang đầu. rong: số điểm ảnh ngang khi vẽ (tối đa 2600 để iPhone không quá tải).
 * Nhớ gọi dong() khi đóng tệp để trả bộ nhớ.
 */
export async function moPdf(blob) {
  const pdf = await napPdf();
  const viec = pdf.getDocument({ data: new Uint8Array(await blob.arrayBuffer()), isEvalSupported: false });
  let t;
  try {
    t = await viec.promise;
  } catch (e) {
    viec.destroy();
    throw new Error(e?.name === 'PasswordException'
      ? 'Tệp PDF này có mật khẩu. Bỏ mật khẩu rồi thêm lại.'
      : 'Không mở được tệp PDF này, có thể tệp bị hỏng.');
  }
  const v1 = (await t.getPage(1)).getViewport({ scale: 1 });
  return {
    soTrang: t.numPages,
    tyLe: v1.width / v1.height,
    async ve(so, canvas, rong) {
      const p = await t.getPage(so);
      const viewport = p.getViewport({ scale: Math.min(2600, rong) / p.getViewport({ scale: 1 }).width });
      canvas.width = Math.floor(viewport.width);
      canvas.height = Math.floor(viewport.height);
      await p.render({ canvas, canvasContext: canvas.getContext('2d'), viewport }).promise;
    },
    dong: () => viec.destroy()
  };
}
