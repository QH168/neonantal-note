// Đóng gói phần tính toán viết bằng Rust (thư mục rust/) thành WebAssembly cho app.
// Kết quả nằm ở rust/pkg/ (không đưa lên kho; npm test và npm run build tự gọi lệnh này).
// Cần: Rust + đích wasm32-unknown-unknown + wasm-bindgen-cli đúng bản ghi trong rust/Cargo.toml.
import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import { homedir } from 'node:os';
import { join, dirname, delimiter } from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..');
const RUST = join(ROOT, 'rust');
const env = { ...process.env };
// Rust cài theo cách chuẩn nằm ở ~/.cargo/bin; cửa sổ lệnh cũ có thể chưa có đường dẫn này.
const cargoBin = join(homedir(), '.cargo', 'bin');
if (existsSync(cargoBin)) env.PATH = cargoBin + delimiter + (env.PATH || env.Path || '');

const chay = (lenh, args) => execFileSync(lenh, args, { cwd: RUST, env, stdio: 'inherit' });

const banCan = /wasm-bindgen = "=([\d.]+)"/.exec(readFileSync(join(RUST, 'Cargo.toml'), 'utf8'))[1];
let banCo = '';
try {
  banCo = execFileSync('wasm-bindgen', ['--version'], { env, encoding: 'utf8' }).trim().split(' ')[1];
} catch {
  console.error(`Thiếu wasm-bindgen. Cài bằng: cargo install wasm-bindgen-cli --version ${banCan} --locked`);
  process.exit(1);
}
if (banCo !== banCan) {
  console.error(`wasm-bindgen đang là ${banCo}, cần ${banCan}. Cài lại: cargo install wasm-bindgen-cli --version ${banCan} --locked`);
  process.exit(1);
}

chay('cargo', ['build', '--workspace', '--release', '--quiet', '--target', 'wasm32-unknown-unknown']);
// loi_tinh: phần tính toán, nạp khi mở app. doc_tep: mở Word/Excel, chỉ nạp khi mở tệp.
for (const goi of ['loi_tinh', 'doc_tep']) chay('wasm-bindgen', [
  '--target', 'web', '--no-typescript', '--remove-name-section', '--out-dir', 'pkg',
  join('target', 'wasm32-unknown-unknown', 'release', goi + '.wasm')
]);
console.log('Đã đóng gói phần Rust vào rust/pkg/.');
