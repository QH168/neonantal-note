import React from 'react';
import ReactDOM from 'react-dom/client';
import App from './App.jsx';
import { napRust } from './lib/rust.js';
import './App.css';

// Nạp phần tính toán viết bằng Rust trước, rồi mới vẽ app (giai đoạn 1, bác sĩ duyệt 08/12/2026).
napRust().then(
  () => ReactDOM.createRoot(document.getElementById('root')).render(
    <React.StrictMode>
      <App />
    </React.StrictMode>
  ),
  (loi) => {
    console.error(loi);
    document.getElementById('root').textContent =
      'Không mở được phần tính toán của app. Hãy đóng app rồi mở lại; dữ liệu trong máy vẫn còn nguyên.';
  }
);
