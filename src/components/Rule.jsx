// Tab Rule: quy định, quy trình của khoa (bác sĩ duyệt giao diện 11/12/2026).
// Luật ngày, tìm, chia nhóm: src/lib/quy-dinh.js (Rust). Ghi dữ liệu: src/lib/actions.js. Xem tệp: XemTep.jsx.
import { useMemo, useRef, useState, useEffect } from 'react';
import {
  addQuyDinh, suaQuyDinh, removeQuyDinh, khoiPhuc, suaBanQuyDinh, themBanQuyDinh, boBanQuyDinh,
  themTepQuyDinh, goTepQuyDinh, traTepQuyDinh
} from '../lib/actions.js';
import { danhSachQuyDinh, banLuc, kiemNgayQuyDinh, chuNgayApDung, cacDong, soanChepQuyDinh } from '../lib/quy-dinh.js';
import { NHAN_TEP, duoiTep, loaiTep, loiTep, thuNhoAnh } from '../lib/mo-tep.js';
import { copyText } from '../lib/clinical.js';
import { addDays, fmtDM, fmtDMY, fmtLong, parseIso } from '../lib/dates.js';
import { useTep, useTuLuu, useBanPhim } from '../hooks.js';
import { useVietTat } from './VietTat.jsx';
import { useHoanTac } from './HoanTac.jsx';
import { KhungLich, monthOfIso } from './Lich.jsx';
import { CalIcon, Chevron, DauChiTietViec, DongBtn, KepIcon, PlusIcon, Sheet, SwipeRow, TrashIcon, giuConTro } from './ui.jsx';
import XemTep, { AnhBlob, chuNang } from './XemTep.jsx';

const LOAI = { qt: 'Quy trình', qd: 'Quy định' };
const NHOM = [['sap', 'Sắp áp dụng'], ['dang', 'Đang áp dụng'], ['het', 'Đã ngừng']];

/** Trạng thái màn hình tab Rule, giữ ở App để đổi tab không mất. tim: null = chưa mở ô tìm; sel: { id, ban }. */
export const ruleQMacDinh = () => ({ loc: '', tim: null, xem: null, thuGon: { het: true }, sel: null, lich: false });

const ngayGon = (iso, nay) => (iso.slice(0, 4) === nay.slice(0, 4) ? fmtDM(iso) : fmtDMY(iso));
const tepCua = (b) => (Array.isArray(b.tep) ? b.tep : []);
/** Map mã tệp → tên, gom từ mọi quy định (để tìm theo tên tệp và chép). */
const tenCacTep = (ds) => new Map(ds.flatMap((q) => Object.entries(q.tenTep || {})));

/** Chia nhóm để vẽ: "sắp" xếp ngày gần nhất trước, chưa rõ ngày ở cuối. */
function nhomRule(ds, q, nay) {
  const r = danhSachQuyDinh(ds, { loc: q.loc, tim: q.tim || '', xem: q.xem, nay, tenTep: tenCacTep(ds) });
  return { sap: [...r.sap].reverse().concat(r.cho), dang: r.dang, het: r.het };
}
/** Số quy định đang áp dụng (đầu trang). */
export const soDangApDung = (ds, nay) => danhSachQuyDinh(ds, { nay }).dang.length;

// ---------- danh sách ----------
function DongRule({ q, b, k, nay, chon, onMo, onXoa }) {
  const ngay = k === 'het' ? 'Ngừng từ ' + ngayGon(q.den, nay) : b.tu ? 'Từ ' + ngayGon(b.tu, nay) : 'Chưa rõ ngày';
  const soTep = tepCua(b).length;
  return (
    <SwipeRow className={'pat-row' + (chon ? ' sel' : '') + (k === 'het' ? ' xong' : '')} kind="quy định" label={q.ten} onDelete={onXoa}>
      <div className="pat-the">
        <button type="button" className="pat-open" aria-label={'Mở ' + q.ten} onClick={onMo} />
        <span className="pat-main">
          <span className="pat-code">{q.ten}</span>
          <span className="muted small rl-phu">{ngay} · {LOAI[q.loai] || LOAI.qd}
            {soTep > 0 && <span className="rl-kep" role="img" aria-label={soTep + ' tệp đính kèm'}><KepIcon />{soTep}</span>}
          </span>
        </span>
      </div>
      {k === 'sap' && b.tu && <span className="left-badge" onClick={onMo}>{b.tu === addDays(nay, 1) ? 'Ngày mai' : chuNgayApDung(b.tu, nay)}</span>}
      {k === 'dang' && b.tu === nay && <span className="left-badge rl-nay" onClick={onMo}>Hôm nay</span>}
    </SwipeRow>
  );
}

function FormThem({ wide, onThem }) {
  const [ten, setTen] = useState('');
  const ref = useRef(null);
  const form = useRef(null);
  const banPhim = useBanPhim();
  useEffect(() => { // thanh Hoàn tác nằm ngay trên thanh này, và danh sách chừa chỗ cuối (như thanh thêm việc)
    if (wide) return undefined;
    const r = document.documentElement;
    r.style.setProperty('--tf-cao', form.current.offsetHeight + 16 + 'px');
    r.classList.add('co-form-viec');
    return () => { r.classList.remove('co-form-viec'); r.style.removeProperty('--tf-cao'); };
  }, [wide]);
  const gui = (e) => {
    e.preventDefault();
    const t = ten.trim();
    if (!t) { ref.current?.focus(); return; }
    setTen('');
    ref.current?.blur();
    onThem(t);
  };
  const o = <>
    <label htmlFor="rule-moi" className="sr-only">Tên quy định mới</label>
    <input ref={ref} id="rule-moi" type="text" className={wide ? 'bare-input' : 'tf-in'} autoComplete="off" placeholder="Ghi quy định mới…"
      value={ten} onChange={(e) => setTen(e.target.value)} />
  </>;
  if (wide) return <form ref={form} className="card row8" onSubmit={gui}>{o}<button type="submit" className="btn primary none">Thêm quy định</button></form>;
  return (
    <form ref={form} className={'task-form-ph' + (banPhim ? ' kb' : '')} onSubmit={gui} style={banPhim ? { transform: `translateY(${-banPhim.duoi}px)` } : undefined}>
      <div className="tf-row">{o}
        <button type="submit" className="tf-plus" aria-label="Thêm quy định" onPointerDown={giuConTro} onMouseDown={giuConTro}><PlusIcon /></button>
      </div>
    </form>
  );
}

const dem = (ds, loai) => ds.reduce((n, q) => n + (!loai || q.loai === loai ? 1 : 0), 0);
function ChipLoc({ ds, q, datQ, className = 'chips noscroll' }) {
  return (
    <div className={className} role="group" aria-label="Lọc theo loại">
      {[['', 'Tất cả'], ['qt', 'Quy trình'], ['qd', 'Quy định']].map(([k, t]) => (
        <button key={k} type="button" className={'chip' + (q.loc === k ? ' on' : '')} aria-pressed={q.loc === k} onClick={() => datQ({ loc: k })}>
          {t}<span className="zone-count">{dem(ds, k)}</span>
        </button>
      ))}
    </div>
  );
}
const OTim = ({ q, datQ, tuMo }) => (
  <input className="input vt-tim" type="search" autoFocus={tuMo} aria-label="Tìm quy định" placeholder="Tên, nội dung hoặc ngày"
    value={q.tim || ''} onChange={(e) => datQ({ tim: e.target.value })} />
);

/** Cột trái trên PC. */
export function RuleBen({ ds, q, datQ }) {
  return <>
    <OTim q={q} datQ={datQ} />
    <ChipLoc ds={ds} q={q} datQ={datQ} className="row8 wrap" />
    <button type="button" className={'btn cal-toggle' + (q.xem ? ' on' : '')} onClick={() => datQ({ lich: true })}>
      <CalIcon /><span className="grow left-text">Tra theo ngày</span>
    </button>
  </>;
}

/** Dòng nhắc ở tab Việc: quy định bắt đầu đúng hôm nay. */
export const NhacRule = ({ muc, onMo }) => muc.map(({ q, b }) => (
  <button key={q.id} type="button" className="rl-nhac" onClick={() => onMo(q, b)}>
    <span className="grow">Hôm nay bắt đầu: {q.ten}</span><Chevron />
  </button>
));

/** ds: quy định còn sống; nay: ngày làm việc hôm nay. */
export default function TabRule({ wide = false, ds, nay, q, datQ }) {
  const hoanTac = useHoanTac();
  const nhom = useMemo(() => nhomRule(ds, q, nay), [ds, q.loc, q.tim, q.xem, nay]); // eslint-disable-line react-hooks/exhaustive-deps
  const dangMo = q.sel && ds.find((x) => x.id === q.sel.id);
  const mo = (x, b) => datQ({ sel: { id: x.id, ban: b.id } });
  const dong = () => datQ({ sel: null });
  const xoa = async (x) => {
    await removeQuyDinh(x.id);
    if (q.sel?.id === x.id) dong();
    hoanTac.hien({ nhan: 'Đã xoá: ' + x.ten, lam: async () => { await khoiPhuc('quy_dinh', x.id); } });
  };
  const them = async (ten) => {
    const x = await addQuyDinh({ ten, loai: q.loc || 'qt', tu: nay });
    datQ({ tim: null, xem: null, sel: { id: x.id, ban: x.ban[0].id } });
  };
  const dongRule = (k) => ({ q: x, b }) => (
    <DongRule key={x.id + b.id} q={x} b={b} k={k} nay={nay} chon={wide && q.sel?.id === x.id && q.sel.ban === b.id} onMo={() => mo(x, b)} onXoa={q.xem ? undefined : () => xoa(x)} />
  );
  const trong = !nhom.sap.length && !nhom.dang.length && !nhom.het.length;
  const danhSach = q.xem ? <>
    <div className="dai-ngay-truoc"><span className="grow">Ngày {fmtDMY(q.xem)} áp dụng {nhom.dang.length} mục</span>
      <button type="button" className="dai-nut" onClick={() => datQ({ xem: null })}>Về hôm nay</button></div>
    <div className="stack8">{nhom.dang.map(dongRule(''))}</div>
  </> : trong ? (
    <div className="empty">{q.tim || q.loc ? 'Không có quy định nào khớp.' : 'Chưa có quy định nào. Ghi tên vào ô “Ghi quy định mới” để thêm.'}</div>
  ) : NHOM.filter(([k]) => nhom[k].length > 0).map(([k, t]) => {
    const mo_ = !q.thuGon[k] || !!q.tim;
    return (
      <section key={k} className="group">
        <h2 className="group-h">
          <button type="button" className="group-btn" aria-expanded={mo_} onClick={() => datQ({ thuGon: { ...q.thuGon, [k]: !q.thuGon[k] } })}>
            <Chevron style={{ transform: `rotate(${mo_ ? 90 : 0}deg)` }} />
            <span className="group-title">{t}</span><span className="muted small">{nhom[k].length} mục</span>
          </button>
        </h2>
        {mo_ && <div className="stack8">{nhom[k].map(dongRule(k))}</div>}
      </section>
    );
  });
  const chiTiet = dangMo && (
    <ChiTietRule key={dangMo.id} wide={wide} q={dangMo} banId={q.sel.ban} nay={nay} onBan={(ban) => datQ({ sel: { id: dangMo.id, ban } })}
      onXoa={() => xoa(dangMo)} onClose={dong} />
  );
  const lich = q.lich && <LichRule wide={wide} ds={ds} nay={nay} xem={q.xem} onChon={(d) => datQ({ xem: d === nay ? null : d, lich: false, sel: null })} onDong={() => datQ({ lich: false })} />;
  if (wide) {
    return <>
      <main className="pc-main exam">{!q.xem && <FormThem wide onThem={them} />}{danhSach}</main>
      {chiTiet && <aside className="card pc-detail rl-ct" aria-label="Chi tiết quy định">{chiTiet}</aside>}
      {lich}
    </>;
  }
  return <>
    {q.tim === null ? <ChipLoc ds={ds} q={q} datQ={datQ} /> : <div className="chips"><OTim q={q} datQ={datQ} tuMo /></div>}
    <main className="ph-main">{danhSach}</main>
    {!q.xem && <FormThem onThem={them} />}
    {chiTiet && <Sheet label="Chi tiết quy định" className="sheet-be rl-ct" onClose={dong}>{chiTiet}</Sheet>}
    {lich}
  </>;
}

// ---------- lịch ----------
function LichRule({ wide, ds, nay, xem, onChon, onDong }) {
  const [month, setMonth] = useState(monthOfIso(xem || nay));
  const so = useMemo(() => {
    const m = {};
    for (const q of ds) for (const b of q.ban) if (b.tu) m[b.tu] = (m[b.tu] || 0) + 1;
    return m;
  }, [ds]);
  return (
    <Sheet label="Tra theo ngày" className="sheet-lich" wide={wide} onClose={onDong}>
      <KhungLich month={month} setMonth={setMonth} today={nay} chon={xem} onPick={onChon} onClose={onDong} label="Tra theo ngày"
        dem={(d) => (so[d] ? { chu: so[d], loai: 'xanh', aria: `, ${so[d]} quy định bắt đầu` } : null)}>
        <p className="lich-ghi">Chạm một ngày để xem hôm đó khoa áp dụng những gì. Số xanh: số quy định bắt đầu ngày đó.</p>
      </KhungLich>
    </Sheet>
  );
}
function LichDoiNgay({ wide, tu, nay, onChon, onDong }) {
  const [month, setMonth] = useState(monthOfIso(tu || nay));
  return (
    <Sheet label="Ngày áp dụng" className="sheet-lich" wide={wide} onClose={onDong}>
      <KhungLich month={month} setMonth={setMonth} today={nay} chon={tu} onPick={onChon} onClose={onDong} label="Ngày áp dụng">
        <div className="grid2">
          <button type="button" className="lich-nay-nut" onClick={() => onChon(nay)}>Hôm nay</button>
          <button type="button" className="lich-nay-nut" onClick={() => onChon(null)}>Chưa rõ ngày</button>
        </div>
      </KhungLich>
    </Sheet>
  );
}

// ---------- chi tiết ----------
/** Nội dung một bản: đọc dạng danh sách, bấm "Sửa" thì thành ô gõ (tự lưu, có viết tắt). */
function NoiDung({ q, b }) {
  const [nd, doi, luu] = useTuLuu(b.nd || '', (x) => { suaBanQuyDinh(q.id, b.id, { nd: x }); });
  const [sua, setSua] = useState(!b.nd);
  const vt = useVietTat(nd, doi, { onBlur: luu });
  const dong = cacDong(nd);
  const The = q.loai === 'qt' && dong.length > 1 ? 'ol' : 'ul';
  return (
    <div className="stack6">
      <div className="row-between">
        <h3 className="be-viec-h">{q.loai === 'qt' ? 'Các bước' : 'Nội dung'}</h3>
        {dong.length > 0 && <button type="button" className="rl-sua" onClick={() => { luu(); setSua(!sua); }}>{sua ? 'Xong' : 'Sửa'}</button>}
      </div>
      {sua
        ? <><textarea className="be-note" rows={6} aria-label="Nội dung" placeholder={q.loai === 'qt' ? 'Mỗi dòng một bước (gõ / để viết tắt)' : 'Mỗi dòng một ý (gõ / để viết tắt)'} {...vt.props} />{vt.strip}</>
        : <The className="rl-nd">{dong.map((x, i) => <li key={i}>{x}</li>)}</The>}
    </div>
  );
}
function ODong({ nhan, goc, luu }) {
  const [v, doi, luuNgay] = useTuLuu(goc || '', luu);
  return <label className="field"><span className="muted small">{nhan}</span><input className="input" autoComplete="off" value={v} onChange={(e) => doi(e.target.value)} onBlur={luuNgay} /></label>;
}

/** Ảnh và tệp của một bản. */
function TepDinhKem({ q, b }) {
  const hoanTac = useHoanTac();
  const ids = tepCua(b);
  const { teps, thieu, sanSang } = useTep(ids);
  const [xem, setXem] = useState(null);
  const [dangThem, setDangThem] = useState(false);
  const anh = teps.filter((t) => loaiTep(t.ten, t.loai) === 'anh');
  const khac = teps.filter((t) => loaiTep(t.ten, t.loai) !== 'anh');
  const them = async (files) => {
    if (!files.length) return;
    setDangThem(true);
    const loi = [], moi = [];
    for (const f of files) {
      const l = loiTep(f);
      if (l) { loi.push(l); continue; }
      try {
        const x = loaiTep(f.name, f.type) === 'anh' ? await thuNhoAnh(f) : f;
        moi.push({ ten: f.name, loai: x.type, du: await x.arrayBuffer() });
      } catch { loi.push(`${f.name}: không đọc được`); }
    }
    try { if (moi.length) await themTepQuyDinh(q.id, b.id, moi); } catch { loi.push('Máy không đủ chỗ để lưu tệp'); moi.length = 0; }
    setDangThem(false);
    hoanTac.hien({ nhan: [moi.length ? `Đã thêm ${moi.length} tệp` : '', ...loi].filter(Boolean).join('. ') });
  };
  const go = async (id) => {
    const ten = q.tenTep?.[id] || 'tệp';
    const viTri = ids.indexOf(id);
    await goTepQuyDinh(q.id, b.id, id);
    hoanTac.hien({ nhan: 'Đã gỡ: ' + ten, lam: () => traTepQuyDinh(q.id, b.id, id, viTri) });
  };
  return (
    <div className="stack8" onPaste={(e) => { const f = [...e.clipboardData.files]; if (f.length) { e.preventDefault(); them(f); } }}
      onDragOver={(e) => e.preventDefault()} onDrop={(e) => { e.preventDefault(); them([...e.dataTransfer.files]); }}>
      <h3 className="be-viec-h">Ảnh và tệp {ids.length > 0 && <span className="muted small">{ids.length}</span>}</h3>
      {anh.length > 0 && <div className="rl-anhs noscroll">{anh.map((t) => <button key={t.id} type="button" className="rl-anh" aria-label={'Mở ảnh ' + t.ten} onClick={() => setXem(t.id)}><AnhBlob blob={t.blob} /></button>)}</div>}
      {[...anh, ...khac].map((t) => (
        <SwipeRow key={t.id} className="todo-row" kind="tệp" label={t.ten} onDelete={() => go(t.id)}>
          <div className="pat-the"><button type="button" className="pat-open" aria-label={'Mở ' + t.ten} onClick={() => setXem(t.id)} />
            <span className="pat-main"><span className="todo-text">{t.ten}</span><span className="muted small">{(duoiTep(t.ten) || 'ảnh').toUpperCase()} · {chuNang(t.blob.size)}</span></span></div>
        </SwipeRow>
      ))}
      {sanSang && thieu.map((id) => (
        <SwipeRow key={id} className="todo-row" kind="tệp" label={q.tenTep?.[id] || 'tệp'} onDelete={() => go(id)}>
          <span className="pat-main"><span className="todo-text">{q.tenTep?.[id] || 'Tệp đính kèm'}</span><span className="warn small">Chưa có trên máy này. Vào Sao lưu và cài đặt để nhập gói tệp.</span></span>
        </SwipeRow>
      ))}
      <label className={'btn rl-them' + (dangThem ? ' disabled' : '')}>
        <input type="file" className="sr-only" multiple accept={NHAN_TEP} disabled={dangThem} onChange={(e) => { const f = [...e.target.files]; e.target.value = ''; them(f); }} />
        <PlusIcon />{dangThem ? 'Đang thêm…' : 'Thêm ảnh hoặc tệp'}
      </label>
      <p className="m0 xsmall muted">Chỉ đính văn bản của khoa, không đính giấy tờ có tên bệnh nhân.</p>
      {xem && <XemTep teps={[...anh, ...khac]} dau={xem} onDong={() => setXem(null)} />}
    </div>
  );
}

function ChiTietRule({ wide, q, banId, nay, onBan, onXoa, onClose }) {
  const hoanTac = useHoanTac();
  const [ten, doiTen, luuTen, datLaiTen, boTen] = useTuLuu(q.ten, (x) => { if (x.trim()) suaQuyDinh(q.id, { ten: x.trim() }); });
  const vtTen = useVietTat(ten, doiTen, { onBlur: () => { luuTen(); if (!ten.trim()) datLaiTen(q.ten); } });
  const [lich, setLich] = useState(false);
  const hien = banLuc(q, nay);
  const b = q.ban.find((x) => x.id === banId) || hien || q.ban[0];
  const ngung = !!(q.den && q.den <= nay);
  const cu = !!(hien && b.tu && b.tu < hien.tu);
  const xep = [...q.ban].sort((x, y) => ((x.tu || '9999') < (y.tu || '9999') ? 1 : -1));
  const sapToi = !ngung && b === hien ? [...xep].reverse().find((x) => x.tu && x.tu > nay) : null;

  const datNgay = async (tu) => {
    const loi = kiemNgayQuyDinh(q, tu, b);
    if (loi) { hoanTac.hien({ nhan: loi }); return; }
    const truoc = b.tu ?? null;
    setLich(false);
    if (truoc === tu) return;
    await suaBanQuyDinh(q.id, b.id, { tu });
    hoanTac.hien({ nhan: tu ? 'Áp dụng từ ' + fmtDMY(tu) : 'Chưa rõ ngày áp dụng', lam: () => suaBanQuyDinh(q.id, b.id, { tu: truoc }) });
  };
  const banMoi = async () => {
    let tu = addDays(nay, 1);
    while (q.ban.some((x) => x.tu === tu)) tu = addDays(tu, 1);
    const id = await themBanQuyDinh(q.id, b.id, tu);
    if (!id) return;
    onBan(id);
    hoanTac.hien({ nhan: 'Đã tạo bản mới, áp dụng từ ' + fmtDM(tu), lam: async () => { await boBanQuyDinh(q.id, id); onBan(b.id); } });
  };
  const doiNgung = async () => {
    const truoc = q.den ?? null;
    await suaQuyDinh(q.id, { den: ngung ? null : nay });
    hoanTac.hien({ nhan: ngung ? 'Đã áp dụng lại' : 'Đã ngừng áp dụng từ hôm nay', lam: () => suaQuyDinh(q.id, { den: truoc }) });
  };
  const chep = async () => {
    const ok = await copyText(soanChepQuyDinh(q, b, new Map(Object.entries(q.tenTep || {}))));
    hoanTac.hien({ nhan: ok === false ? 'Chưa chép được. Hãy thử lại.' : 'Đã chép, dán vào Zalo để gửi' });
  };
  return <>
    <DauChiTietViec id="ten-rule" nhan="Tên quy định" ten={ten} vt={vtTen} onClose={onClose} />
    {cu && !ngung && <div className="dai-ngay-truoc"><span className="grow">Bản cũ, đã được thay từ {ngayGon(hien.tu, nay)}</span><button type="button" className="dai-nut" onClick={() => onBan(hien.id)}>Bản nay</button></div>}
    {sapToi && <div className="dai-ngay-truoc"><span className="grow">Có bản mới từ {ngayGon(sapToi.tu, nay)}</span><button type="button" className="dai-nut" onClick={() => onBan(sapToi.id)}>Xem</button></div>}
    <div className="rl-moc">
      <span className="grow"><span>Áp dụng từ</span><b>{b.tu ? fmtLong(parseIso(b.tu)) : 'Chưa rõ ngày'}</b>
        <span>{ngung ? 'Đã ngừng từ ' + fmtDMY(q.den) : cu ? 'Bản cũ' : b.tu ? chuNgayApDung(b.tu, nay) : 'Đặt ngày khi có thông báo'}</span></span>
      <button type="button" className="btn" onClick={() => setLich(true)}>Đổi ngày</button>
    </div>
    <div className="seg full" role="group" aria-label="Loại">
      {['qt', 'qd'].map((k) => <button key={k} type="button" aria-pressed={q.loai === k} onClick={() => { if (q.loai !== k) suaQuyDinh(q.id, { loai: k }); }}>{LOAI[k]}</button>)}
    </div>
    <NoiDung key={'nd' + b.id} q={q} b={b} />
    <TepDinhKem key={'tep' + b.id} q={q} b={b} />
    <div className="grid2">
      <ODong nhan="Chủ đề" goc={q.chuDe} luu={(x) => { suaQuyDinh(q.id, { chuDe: x }); }} />
      <ODong nhan="Nơi ban hành" goc={q.nguon} luu={(x) => { suaQuyDinh(q.id, { nguon: x }); }} />
    </div>
    <div className="may-hang">
      <span className="trang-thai-chu" id="rule-nhac">Nhắc ở tab Việc ngày bắt đầu</span>
      <button type="button" role="switch" className="cong-tac" aria-checked={!!q.nhac} aria-labelledby="rule-nhac" onClick={() => suaQuyDinh(q.id, { nhac: !q.nhac })}>
        <span className="cong-tac-ray" aria-hidden="true"><span className="cong-tac-nut" /></span>
      </button>
    </div>
    {q.ban.length > 1 && (
      <div className="stack8">
        <h3 className="be-viec-h">Các lần thay đổi</h3>
        {xep.map((x) => (
          <button key={x.id} type="button" className={'xem-viec rl-lan' + (x === b ? ' on' : '')} aria-pressed={x === b} onClick={() => onBan(x.id)}>
            <span className="xem-viec-chu">{x.tu ? 'Từ ' + fmtDMY(x.tu) : 'Chưa rõ ngày'}</span>
            <span className="muted small">{x === b ? 'Đang xem' : x === hien ? 'Đang áp dụng' : !x.tu || x.tu > nay ? 'Sắp áp dụng' : 'Bản cũ'}</span>
          </button>
        ))}
      </div>
    )}
    <div className="grid2 rl-nut">
      {!ngung && <button type="button" className="btn tint" onClick={banMoi}>Cập nhật bản mới</button>}
      <button type="button" className="btn" onClick={chep}>Chép để gửi</button>
      <button type="button" className="btn" onClick={doiNgung}>{ngung ? 'Áp dụng lại' : 'Ngừng áp dụng'}</button>
    </div>
    <div className="row8 sheet-r4">
      <DongBtn className="sheet-del-task" onClose={() => { boTen(); onXoa(); }}><TrashIcon size={18} />Xoá quy định</DongBtn>
      <span className="grow" />
      <DongBtn className="btn primary big sheet-done" onClose={onClose}>Xong</DongBtn>
    </div>
    {lich && <LichDoiNgay wide={wide} tu={b.tu || null} nay={nay} onChon={datNgay} onDong={() => setLich(false)} />}
  </>;
}
