import { useEffect, useState } from 'react';
import { useLiveQuery } from 'dexie-react-hooks';
import { db, requestPersistentStorage } from '../db.js';
import {
  isIOS, hasFolderAccess, canShareFiles, prepareBackupFile, shareFile, downloadFile,
  chooseBackupFolder, getBackupFolder, saveToFolder, findLatestInFolder,
  importBackupFile, markExported
} from '../lib/backup.js';
import { chuanBiGoiTep, danhDauTepDaSaoLuu, nhapGoiTep } from '../lib/sao-luu-tep.js';
import { datMocNgayLamViec } from '../lib/actions.js';
import { nhanMoc, giaiThichMoc, MOC_HOP_LE } from '../lib/cai-dat.js';
import { useMocNgayLamViec } from '../hooks.js';
import { SheetHead } from './ui.jsx';

const fmt = (ts) => (ts ? new Date(ts).toLocaleString('vi-VN') : 'chưa có');

const CHE_DO_NHAN = [['light', 'Sáng'], ['dark', 'Tối'], ['auto', 'Theo máy']];

/** Bảng "Sao lưu và cài đặt": sao lưu (như cũ) + chọn giao diện Sáng / Tối / Theo máy. */
export default function BackupPanel({ onClose, cheDo, onDoiCheDo, tep = { chua: 0, thieu: 0 } }) {
  const [msg, setMsg] = useState('');
  const [busy, setBusy] = useState(false);
  const [pendingFile, setPendingFile] = useState(null); // khi iOS chặn lần chia sẻ đầu
  const [persisted, setPersisted] = useState(null);
  const moc = useMocNgayLamViec(); // mốc ngày làm việc của máy này (meta, không vào file sao lưu); đổi là App đổi ngay

  const lastExport = useLiveQuery(() => db.meta.get('lastExport'))?.value;
  const lastImport = useLiveQuery(() => db.meta.get('lastImport'))?.value;
  const folder = useLiveQuery(() => db.meta.get('backupDir'))?.value;
  const pcFolder = hasFolderAccess() && !isIOS();

  useEffect(() => { requestPersistentStorage().then(setPersisted).catch(() => setPersisted(false)); }, []);

  const overdue = !lastExport || Date.now() - lastExport.at > 24 * 3600 * 1000;
  const run = async (fn) => {
    setBusy(true); setMsg('');
    try { await fn(); } catch (e) {
      if (e?.name !== 'AbortError') setMsg('Lỗi: ' + (e?.message || e));
    } finally { setBusy(false); }
  };

  const handleExport = () => run(async () => {
    const file = await prepareBackupFile();
    if (pcFolder) {
      const dir = (await getBackupFolder()) || (await chooseBackupFolder());
      await saveToFolder(dir, file);
      await markExported(file.name);
      setMsg(`Đã lưu ${file.name} vào thư mục ${dir.name}. OneDrive sẽ tự đồng bộ.`);
      return;
    }
    if (canShareFiles(file)) {
      try {
        await shareFile(file);
      } catch (e) {
        if (e?.name === 'NotAllowedError') { setPendingFile(file); setMsg('Bấm nút "Chia sẻ file" bên dưới.'); return; }
        throw e;
      }
      await markExported(file.name);
      setMsg('Đã mở bảng Chia sẻ. Chọn OneDrive → thư mục GhiChuSoSinh.');
      return;
    }
    downloadFile(file);
    await markExported(file.name);
    setMsg(`Đã tải ${file.name} về máy. Hãy chép file vào thư mục OneDrive.`);
  });

  const handleSharePending = () => run(async () => {
    await shareFile(pendingFile);
    await markExported(pendingFile.name);
    setPendingFile(null);
    setMsg('Đã mở bảng Chia sẻ.');
  });

  const report = (file, r) => setMsg(`Đã nhập ${file.name}: thêm ${r.added}, cập nhật ${r.updated}, giữ nguyên ${r.skipped}.`);
  const handlePickFile = (e) => {
    const file = e.target.files?.[0];
    e.target.value = '';
    if (!file) return;
    run(async () => report(file, await importBackupFile(file)));
  };
  const handleImportLatest = () => run(async () => {
    const dir = await getBackupFolder();
    if (!dir) { setMsg('Chưa chọn thư mục OneDrive.'); return; }
    const file = await findLatestInFolder(dir, { excludeDevice: 'pc' });
    if (!file) { setMsg('Không thấy file sao lưu nào từ iPhone trong thư mục.'); return; }
    report(file, await importBackupFile(file));
  });

  // ----- Ảnh và tệp đính kèm của tab Rule: gói .zip riêng -----
  const [goiCho, setGoiCho] = useState(null); // { file, ids } khi iPhone đòi bấm thêm một lần mới mở được bảng Chia sẻ
  const xuatTep = () => run(async () => {
    const goi = await chuanBiGoiTep();
    if (!goi.ids.length) { setMsg('Chưa có ảnh hoặc tệp đính kèm nào để sao lưu.'); return; }
    if (pcFolder) {
      const dir = (await getBackupFolder()) || (await chooseBackupFolder());
      await saveToFolder(dir, goi.file);
      await danhDauTepDaSaoLuu(goi.ids);
      setMsg(`Đã lưu ${goi.ids.length} tệp đính kèm vào thư mục ${dir.name}.`);
      return;
    }
    if (canShareFiles(goi.file)) { setGoiCho(goi); setMsg('Gói tệp đã sẵn sàng. Bấm "Chia sẻ gói tệp" bên dưới.'); return; }
    downloadFile(goi.file);
    await danhDauTepDaSaoLuu(goi.ids);
    setMsg(`Đã tải ${goi.file.name} về máy. Hãy chép vào thư mục OneDrive.`);
  });
  const chiaSeTep = () => run(async () => {
    await shareFile(goiCho.file);
    await danhDauTepDaSaoLuu(goiCho.ids);
    setGoiCho(null);
    setMsg('Đã chia sẻ gói tệp đính kèm.');
  });
  const chonGoi = (e) => {
    const file = e.target.files?.[0];
    e.target.value = '';
    if (!file) return;
    run(async () => {
      const r = await nhapGoiTep(file);
      setMsg(`Đã nhập gói tệp: thêm ${r.them}, máy đã có ${r.daCo}.` + (r.hong.length ? ` ${r.hong.length} tệp bị hỏng: ${r.hong.join(', ')}.` : ''));
    });
  };

  return (
    <>
      <SheetHead title="Sao lưu và cài đặt" onClose={onClose} closeLabel="Đóng sao lưu và cài đặt" />
      <h3 className="bold m0">Sao lưu lên OneDrive</h3>
      <div className="stack4">
        <p className={'m0 small ' + (overdue ? 'warn' : 'muted')}>
          Lần xuất gần nhất: {fmt(lastExport?.at)}{overdue && ' — nên xuất bản sao lưu hôm nay'}
        </p>
        <p className="m0 small muted">Lần nhập gần nhất: {fmt(lastImport?.at)}{lastImport && ` (${lastImport.file})`}</p>
      </div>

      <div className="row8">
        <button type="button" className="btn primary btn-half" disabled={busy} onClick={handleExport}>Xuất sao lưu</button>
        <label className={'btn btn-half' + (busy ? ' disabled' : '')}>
          Nhập từ file…
          <input type="file" accept=".json,application/json" hidden onChange={handlePickFile} disabled={busy} />
        </label>
      </div>
      {pendingFile && <button type="button" className="btn primary" onClick={handleSharePending}>Chia sẻ file</button>}

      {pcFolder && (
        <div className="row8 wrap">
          <button type="button" className="btn ghost" disabled={busy} onClick={() => run(async () => {
            const d = await chooseBackupFolder(); setMsg(`Đã chọn thư mục: ${d.name}`);
          })}>{folder ? `Thư mục: ${folder.name} (đổi)` : 'Chọn thư mục OneDrive'}</button>
          {folder && <button type="button" className="btn ghost" disabled={busy} onClick={handleImportLatest}>Lấy bản mới nhất từ iPhone</button>}
        </div>
      )}


      <div className="muted xsmall">
        Dữ liệu nằm trong máy này{persisted ? ' và đã được trình duyệt giữ lâu dài' : ''}. Xuất sao lưu lên OneDrive mỗi ngày để
        không mất khi đổi máy; nhập file ở máy kia để có cùng dữ liệu.
        {persisted === false && isIOS() && ' Trên iPhone, luôn mở app bằng icon ở Màn hình chính.'}
      </div>

      <hr className="hr" />
      <h3 className="bold m0">Ảnh và tệp đính kèm (tab Rule)</h3>
      <p className={'m0 small ' + (tep.chua || tep.thieu ? 'warn' : 'muted')}>
        {tep.chua ? `Còn ${tep.chua} tệp đính kèm chưa sao lưu. ` : ''}{tep.thieu ? `Thiếu ${tep.thieu} tệp trên máy này, hãy nhập gói tệp. ` : ''}
        {!tep.chua && !tep.thieu && 'Sao lưu riêng vì nặng hơn. Không có tệp nào đang chờ sao lưu.'}
      </p>
      <div className="row8">
        <button type="button" className="btn btn-half" disabled={busy} onClick={xuatTep}>Xuất gói tệp</button>
        <label className={'btn btn-half' + (busy ? ' disabled' : '')}>
          Nhập gói tệp…
          <input type="file" accept=".zip,application/zip" hidden onChange={chonGoi} disabled={busy} />
        </label>
      </div>
      {goiCho && <button type="button" className="btn primary" disabled={busy} onClick={chiaSeTep}>Chia sẻ gói tệp</button>}

      {msg && <p role="status" className="msg">{msg}</p>}

      <hr className="hr" />
      <h3 className="bold m0" id="gd-tieu-de">Giao diện</h3>
      <div className="seg full" role="group" aria-labelledby="gd-tieu-de">
        {CHE_DO_NHAN.map(([k, nhan]) => (
          <button key={k} type="button" aria-pressed={cheDo === k} onClick={() => onDoiCheDo(k)}>{nhan}</button>
        ))}
      </div>

      <hr className="hr" />
      <h3 className="bold m0">Ngày làm việc</h3>
      <div className="row10">
        <label htmlFor="cd-moc" className="grow moc-nhan">Ngày làm việc bắt đầu lúc</label>
        <select id="cd-moc" className="select moc-chon" value={moc ?? 420} onChange={(e) => datMocNgayLamViec(Number(e.target.value))}>
          {MOC_HOP_LE.map((m) => <option key={m} value={m}>{nhanMoc(m)}</option>)}
        </select>
      </div>
      <p className="m0 small muted" id="cd-moc-giai-thich">{giaiThichMoc(moc)}</p>

      <hr className="hr" />
      <h3 className="bold m0">Cử chỉ</h3>
      <dl className="cu-chi">
        <dt>Vuốt phải</dt><dd>Đánh dấu xong</dd>
        <dt>Vuốt trái</dt><dd>Xoá, có hoàn tác</dd>
        <dt>Chạm 2 lần</dt><dd>Chi tiết việc: sửa, nhãn, ghi chú, bỏ đánh dấu</dd>
        <dt>Gõ /</dt><dd>Viết tắt, ví dụ /kmdm rồi dấu cách</dd>
      </dl>
      <p className="m0 small muted">Dòng nhắc cử chỉ chỉ hiện 3 lần mở đầu và khi danh sách trống.</p>
    </>
  );
}
