// Xem ảnh và tệp đính kèm ngay trong app (tab Rule, bác sĩ duyệt 11/12/2026). Phủ kín màn hình, không gửi tệp đi đâu.
// Đọc tệp: src/lib/mo-tep.js (ảnh, Word, Excel, chữ) và src/lib/mo-pdf.js (PDF), chỉ nạp khi mở.
import { useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { loaiTep, docWord, docBang, docChu } from '../lib/mo-tep.js';
import { moPdf } from '../lib/mo-pdf.js';
import { XIcon } from './ui.jsx';

export const chuNang = (n) => (n < 1048576 ? Math.max(1, Math.round(n / 1024)) + ' KB' : (n / 1048576).toFixed(1).replace('.', ',') + ' MB');

/** Ảnh từ Blob; tự trả bộ nhớ khi gỡ. */
export function AnhBlob({ blob, alt = '' }) {
  const [url, setUrl] = useState('');
  useEffect(() => {
    const u = URL.createObjectURL(blob);
    setUrl(u);
    return () => URL.revokeObjectURL(u);
  }, [blob]);
  return url ? <img src={url} alt={alt} /> : null;
}

const PHONG_TO_DA = 4;
const kep = (n) => Math.min(PHONG_TO_DA, Math.max(1, n));

/** Một trang PDF: chỉ vẽ khi sắp cuộn tới. */
function TrangPdf({ pdf, so, khung }) {
  const ref = useRef(null);
  const [tyLe, setTyLe] = useState(pdf.tyLe);
  const [loi, setLoi] = useState(false);
  useEffect(() => {
    const o = ref.current;
    const soi = new IntersectionObserver((ms) => {
      if (!ms.some((m) => m.isIntersecting)) return;
      soi.disconnect();
      pdf.ve(so, o, 2 * khung.current.clientWidth * Math.min(window.devicePixelRatio || 1, 2))
        .then(() => setTyLe(o.width / o.height), () => setLoi(true));
    }, { root: khung.current, rootMargin: '400px' });
    soi.observe(o);
    return () => soi.disconnect();
  }, [pdf, so, khung]);
  return <>
    <canvas ref={ref} className="xt-trang" style={{ aspectRatio: String(tyLe) }} role="img" aria-label={'Trang ' + so} />
    {loi && <p className="empty">Không vẽ được trang {so}.</p>}
  </>;
}

/** Nội dung Word: các khối chữ, bảng, ảnh (rust/doc-tep/src/word.rs). Chỉ là chữ, không chèn mã HTML của tệp. */
function KhoiWord({ khoi, anh }) {
  return khoi.map((k, i) => {
    if (k.kieu === 'anh') return anh[k.so] ? <AnhBlob key={i} blob={anh[k.so]} alt="Hình trong tệp" /> : <p key={i} className="muted small">(Hình này chưa xem được trong app)</p>;
    if (k.kieu === 'bang') {
      return <div key={i} className="xt-cuon"><table><tbody>{k.hang.map((h, j) => (
        <tr key={j}>{h.map((o, n) => <td key={n} colSpan={o.rong}><KhoiWord khoi={o.khoi} anh={anh} /></td>)}</tr>))}</tbody></table></div>;
    }
    const The = k.cap ? (k.cap === 1 ? 'h3' : 'h4') : 'p';
    return (
      <The key={i} className={k.dau ? 'xt-muc' : undefined} style={{ textAlign: k.giua ? 'center' : undefined, marginLeft: k.thut ? k.thut * 20 : undefined }}>
        {k.dau && <span className="xt-dau">{k.dau}</span>}
        <span>{k.doan.map((d, j) => <span key={j} style={{ fontWeight: d.dam ? 700 : undefined, fontStyle: d.nghieng ? 'italic' : undefined, textDecoration: d.gach ? 'underline' : undefined }}>{d.chu}</span>)}</span>
      </The>
    );
  });
}

const BangExcel = ({ trang }) => trang.map((t, i) => (
  <section key={i}>
    {t.ten && <h4>{t.ten}</h4>}
    {t.hang.length
      ? <div className="xt-cuon"><table><tbody>{t.hang.map((h, j) => <tr key={j}>{h.map((o, n) => <td key={n}>{o}</td>)}</tr>)}</tbody></table></div>
      : <p className="muted">Trang này trống.</p>}
    {t.tongDong > t.hang.length && t.hang.length >= 500 && <p className="muted small">Chỉ hiện 500 dòng đầu trong {t.tongDong} dòng.</p>}
  </section>
));

/** teps: [{ id, ten, loai, blob }]; dau: mã tệp mở đầu tiên. */
export default function XemTep({ teps, dau, onDong }) {
  const [ds] = useState(teps); // giữ nguyên danh sách lúc mở, kể cả khi dữ liệu phía sau vẽ lại
  const [i, setI] = useState(() => Math.max(0, ds.findIndex((t) => t.id === dau)));
  const [nd, setNd] = useState(null); // { loai, ... } | { loi }
  const [z, setZ] = useState(1);
  const khung = useRef(null);
  const nutDong = useRef(null);
  const ngon = useRef(null);
  const t = ds[i];
  const dongRef = useRef(onDong);
  dongRef.current = onDong;

  useEffect(() => {
    let het = false, pdf = null;
    setNd(null); setZ(1);
    if (khung.current) khung.current.scrollTop = 0;
    const loai = loaiTep(t.ten, t.loai);
    const doc = async () => {
      if (loai === 'anh') return { blob: t.blob };
      if (loai === 'pdf') { pdf = await moPdf(t.blob); if (het) pdf.dong(); return { pdf }; }
      if (loai === 'word') return docWord(t.blob);
      if (loai === 'bang') return { trang: await docBang(t.blob, t.ten) };
      if (loai === 'chu') return { chu: await docChu(t.blob) };
      throw new Error('App chưa mở được loại tệp này.');
    };
    doc().then((x) => { if (!het) setNd({ loai, ...x }); },
      (e) => { if (!het) setNd({ loi: e?.message && /[à-ỹ]/i.test(e.message) ? e.message : 'Không mở được tệp này, có thể tệp bị hỏng.' }); });
    return () => { het = true; pdf?.dong(); };
  }, [t]);

  useEffect(() => {
    const truoc = document.activeElement;
    nutDong.current?.focus({ preventScroll: true });
    const phim = (e) => {
      if (e.key === 'Escape') { e.stopImmediatePropagation(); dongRef.current(); }
      else if (e.key === 'ArrowLeft') setI((x) => Math.max(0, x - 1));
      else if (e.key === 'ArrowRight') setI((x) => Math.min(ds.length - 1, x + 1));
    };
    window.addEventListener('keydown', phim, true);
    return () => { window.removeEventListener('keydown', phim, true); truoc?.focus?.({ preventScroll: true }); };
  }, [ds]);

  // chụm hai ngón để phóng to; giữ chỗ đang nhìn khi đổi cỡ
  const zRef = useRef(1);
  const phong = (m, cx, cy) => {
    const k = khung.current, cu = zRef.current, moi = kep(m);
    if (!k || moi === cu) return;
    const x = cx ?? k.clientWidth / 2, y = cy ?? k.clientHeight / 2;
    const tx = (k.scrollLeft + x) / cu, ty = (k.scrollTop + y) / cu;
    zRef.current = moi; setZ(moi);
    requestAnimationFrame(() => { k.scrollLeft = tx * moi - x; k.scrollTop = ty * moi - y; });
  };
  useEffect(() => { zRef.current = z; }, [z]);
  const phongRef = useRef(phong);
  phongRef.current = phong;
  useEffect(() => {
    const k = khung.current;
    const kc = (a) => Math.hypot(a[0].clientX - a[1].clientX, a[0].clientY - a[1].clientY);
    const dauCham = (e) => { ngon.current = e.touches.length === 2 ? { d: kc(e.touches), z: zRef.current } : null; };
    const keo = (e) => {
      if (e.touches.length !== 2 || !ngon.current) return;
      e.preventDefault();
      const a = e.touches, r = k.getBoundingClientRect();
      phongRef.current(ngon.current.z * kc(a) / ngon.current.d, (a[0].clientX + a[1].clientX) / 2 - r.left, (a[0].clientY + a[1].clientY) / 2 - r.top);
    };
    const thoi = (e) => { if (e.touches.length < 2) ngon.current = null; };
    k.addEventListener('touchstart', dauCham, { passive: true });
    k.addEventListener('touchmove', keo, { passive: false });
    k.addEventListener('touchend', thoi);
    return () => { k.removeEventListener('touchstart', dauCham); k.removeEventListener('touchmove', keo); k.removeEventListener('touchend', thoi); };
  }, []);

  const laChu = nd && !nd.loi && nd.loai !== 'anh' && nd.loai !== 'pdf';
  return createPortal(
    <div className="xt" role="dialog" aria-modal="true" aria-label="Xem tệp">
      <div className="xt-dau-trang">
        <div className="grow">
          <div className="xt-ten">{t.ten}</div>
          <div className="muted small">{ds.length > 1 ? `Tệp ${i + 1}/${ds.length} · ` : ''}{chuNang(t.blob.size)}{nd?.pdf ? ` · ${nd.pdf.soTrang} trang` : ''}</div>
        </div>
        <button ref={nutDong} type="button" className="icon-btn" aria-label="Đóng tệp" onClick={onDong}><XIcon /></button>
      </div>
      <div ref={khung} className="xt-than" tabIndex={0}
        onDoubleClick={(e) => { const r = khung.current.getBoundingClientRect(); phong(z > 1 ? 1 : 2.5, e.clientX - r.left, e.clientY - r.top); }}>
        {!nd ? <p className="empty">Đang mở tệp…</p> : nd.loi ? <p className="empty">{nd.loi}</p> : (
          <div className={'xt-ruot' + (laChu ? ' xt-giay' : '')} style={{ '--z': z }}>
            {nd.loai === 'anh' && <AnhBlob blob={nd.blob} alt={t.ten} />}
            {nd.loai === 'pdf' && Array.from({ length: nd.pdf.soTrang }, (_, n) => <TrangPdf key={t.id + n} pdf={nd.pdf} so={n + 1} khung={khung} />)}
            {nd.loai === 'word' && (nd.khoi.length ? <KhoiWord khoi={nd.khoi} anh={nd.anh} /> : <p className="muted">Tệp này không có chữ.</p>)}
            {nd.loai === 'bang' && <BangExcel trang={nd.trang} />}
            {nd.loai === 'chu' && <pre>{nd.chu}</pre>}
          </div>
        )}
      </div>
      <div className="xt-chan">
        <button type="button" className="round-btn" aria-label="Thu nhỏ" disabled={z <= 1} onClick={() => phong(z - 0.5)}>−</button>
        <button type="button" className="round-btn" aria-label="Phóng to" disabled={z >= PHONG_TO_DA} onClick={() => phong(z + 0.5)}>+</button>
        {ds.length > 1 && <>
          <button type="button" className="btn grow" disabled={i === 0} onClick={() => setI(i - 1)}>Tệp trước</button>
          <button type="button" className="btn grow" disabled={i === ds.length - 1} onClick={() => setI(i + 1)}>Tệp sau</button>
        </>}
      </div>
    </div>,
    document.body
  );
}
