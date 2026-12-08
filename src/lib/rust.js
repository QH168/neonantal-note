// Cầu nối tới phần tính toán viết bằng Rust (thư mục rust/, giai đoạn 1, bác sĩ duyệt 08/12/2026).
// Các tệp trong src/lib/ giữ nguyên tên hàm và cách gọi; bên trong chuyển phép tính sang đây.
// Phần Rust chỉ tính: không đọc đồng hồ, không đọc cơ sở dữ liệu, không gửi gì ra mạng.
// Tệp rust/pkg/ do `node scripts/dung-rust.mjs` tạo (npm test và npm run build tự chạy).
import * as rs from '../../rust/pkg/loi_tinh.js';

const TEP_WASM = new URL('../../rust/pkg/loi_tinh_bg.wasm', import.meta.url);
let daNap = false;

// Node (npm test): nạp ngay từ tệp trên máy. Trình duyệt: src/main.jsx gọi napRust() trước khi vẽ app.
const fs = globalThis.process?.getBuiltinModule?.('node:fs');
if (fs) {
  rs.initSync({ module: fs.readFileSync(TEP_WASM) });
  daNap = true;
}

/** Nạp phần Rust trong trình duyệt (một lần). Tệp .wasm nằm cùng chỗ với app, được lưu sẵn để dùng khi mất mạng. */
export async function napRust() {
  if (daNap) return;
  await rs.default({ module_or_path: TEP_WASM });
  daNap = true;
}

export default rs;
