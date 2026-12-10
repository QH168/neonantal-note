# Nhật ký thay đổi

> Mục mới nhất ở trên cùng. Agent Ghi chép thêm một mục sau mỗi lần nâng cấp.

## Chờ duyệt (bác sĩ quyết, rồi giao phiếu việc)

| # | Phát hiện | Mức | Đề xuất | Agent |
|---|---|---|---|---|
| 1 | Cuộn dọc danh sách và cử chỉ mới (vuốt phải/trái 1/3 trên Việc, việc của bé, thư viện) bằng ngón tay thật, cùng bàn phím iPhone thật với bảng chi tiết việc, chưa kiểm được bằng máy (Chromium headless) — bác sĩ thử trên iPhone. | Lưu ý | Bác sĩ thử cuộn dọc, vuốt phải/trái và gõ trong chi tiết việc trên iPhone; nếu vướng thì giao phiếu chỉnh. | Giao diện |
| 8 | Chữ chip khu trống `#6B7F91` do đặc tả chốt đo 4,14:1 trên trắng và 3,84:1 trên nền trang, dưới 4,5:1. | Lưu ý | Đề xuất đổi `--chipZero` (sáng) sang `#5E7183` (5,04:1 trên trắng, 4,67:1 trên nền trang). Hỏi bác sĩ. | Giao diện |
| 9 | Dòng nhắc cử chỉ hiện cả khi danh sách của ngày trống, kể cả sau 3 lần mở đầu (đúng chữ đặc tả mục 2.3, khác hành vi cũ là ẩn khi trống). | Lưu ý | Hỏi bác sĩ giữ theo đặc tả hay chỉ hiện trong 3 lần mở đầu. | Giao diện |
| 10 | Đếm "3 lần mở" tính theo lần tải trang; trên iPhone, app tiếp tục từ nền không tính là lần mở mới. | Lưu ý | Chấp nhận; nếu bác sĩ muốn đếm cả lần quay lại từ nền thì đổi `useLanMoApp` (sự kiện `visibilitychange`). | Giao diện |
| 12 | Chromium headless nuốt cú chạm đầu tiên sau khi đóng Thư viện viết tắt (script chụp đã vòng qua bằng cách chạm vùng trống trước). | Lưu ý | Bác sĩ thử trên iPhone: đóng Thư viện viết tắt rồi chạm 2 lần vào một việc, xem có bị mất cú chạm đầu không. | Giao diện |
| 13 | Màu nền vuốt trái qua mốc ở bản tối `--swL2` `#7A3A33` chỉ 1,92:1 so với bề mặt và 2,17:1 so với nền trang; bước từ `--swL` sang `--swL2` là 1,36:1, nhìn thấy nhưng nhẹ. Giữ vì đó không phải chữ và dòng đang chuyển động kèm theo. | Lưu ý | Hỏi bác sĩ: nếu khó nhận ra mốc ở bản tối thì làm đậm `--swL2` hoặc thêm dấu hiệu khác. | Giao diện |
| 14 | Ở màn 320px, huy hiệu số việc quá hạn đè nhẹ lên góc nút lịch. | Lưu ý | Chỉnh vị trí huy hiệu nếu bác sĩ dùng máy nhỏ; không ảnh hưởng iPhone 15. | Giao diện |
| 17 | Vuốt chéo nghiêng ngang (tới 45° so với phương ngang, đã đo thử ở khoảng 35°) vẫn tính là vuốt (`huongCuChi` trong `src/lib/vuot.js`), nên có thể vô tình xong hoặc xoá khi cuộn bằng ngón cái. | Lưu ý | Bác sĩ thử cuộn bằng ngón cái trên iPhone; nếu vướng thì siết góc trong `src/lib/vuot.js`. | Giao diện |
| 18 | iPhone không rung khi qua mốc 1/3 vì Safari không hỗ trợ `navigator.vibrate`; chỉ đổi màu nền. | Lưu ý | Chấp nhận (không có cách khác trên Safari); nhắc bác sĩ để khỏi tưởng lỗi. | Giao diện |
| 19 | Dòng trạng thái "Đã xong lúc hh:mm" trong chi tiết chỉ có chữ xám; canvas có tích xanh và chữ xanh. Lệch nhỏ so với thiết kế. | Lưu ý | Chỉnh màu và thêm tích xanh nếu bác sĩ muốn. | Giao diện |
| 21 | Lọc khu BM cũ rồi thêm việc: việc mới vào khu mặc định (khu đầu của danh sách), không hiện dưới bộ lọc BM. Giống trước 9.3. | Lưu ý | Chấp nhận, hoặc hỏi bác sĩ có muốn việc thêm lúc đang lọc BM hiện luôn ở BM không. | Giao diện |
| 22 | Ô thêm việc đã có chữ, đã chọn khu, rồi chạm chip lọc khác ở trên: khu của form tự đổi theo chip mới, nhãn giữ. | Lưu ý | Hỏi bác sĩ có muốn khu đã chọn tay được giữ không. | Giao diện |
| 23 | Đổi sang tab Khám rồi quay về: chữ đang gõ dở trong ô thêm việc bị mất. | Lưu ý | Hỏi bác sĩ có muốn giữ chữ gõ dở không. | Giao diện |
| 24 | Chạm lại vào ô thêm việc đúng lúc ô đang thu lại (khoảng ~80ms): cú chạm có thể trượt, không tạo việc, không có nhãn ẩn. | Lưu ý | Chấp nhận; bác sĩ thử trên iPhone, nếu gặp nhiều thì chỉnh thời gian hoãn. | Giao diện |
| 25 | Chạm vào chip, nhãn, "+", Hoàn tác khi bàn phím iPhone thật đang mở: bàn phím có tụt không và thanh thêm việc có sát trên bàn phím không, chưa kiểm được (chỉ thử bằng `visualViewport` giả). | Lưu ý | Bác sĩ thử trên iPhone; nếu vướng thì giao phiếu chỉnh. | Giao diện |
| 26 | Trong chi tiết bé, sau khi xoá việc của bé, thanh Hoàn tác che "Xoá khỏi hôm nay" và "Xong" trong 6 giây; nút Hoàn tác nằm đè lên nút "Xong", chạm vào đó sẽ khôi phục việc vừa xoá thay vì đóng bảng. Hướng an toàn, không mất việc. (Gộp từ #11 và #20 cũ về thanh Hoàn tác che nút đáy chi tiết bé.) | Lưu ý | Hướng an toàn, không mất việc. Hỏi bác sĩ có chấp nhận như hiện nay không. | Giao diện |
| 27 | Bấm "+" trên dòng phòng hai lần nhanh có thể tạo bé rỗng thừa, nhất là nhấp đúp trên PC; xoá được bằng "Xoá khỏi hôm nay". | Lưu ý | Đề xuất chống bấm đôi (bỏ qua lần bấm thứ hai trong lúc đang thêm). | Giao diện |
| 28 | Trong chi tiết bé iPhone, bấm "+" thêm việc liên tiếp rất nhanh (dưới ~450ms) có thể trượt khi bảng đang giãn, chữ cũ nằm lại và nối với chữ gõ tiếp. Đo trên Chromium giả lập; chờ bình thường không gặp. | Lưu ý | Bác sĩ thử trên máy thật; nếu gặp thì giao phiếu chỉnh. | Giao diện |
| 29 | Ô nhập ghi "Tuổi thai" (tuổi thai lúc sinh), ô kết quả ghi "Hiệu chỉnh"; đúng canvas 16b nhưng đọc nhanh có thể nhầm. | Lưu ý | Hỏi bác sĩ khi dùng thật có muốn đổi nhãn ô nhập thành "Tuổi thai lúc sinh" không. | Giao diện |
| 30 | Vuốt phải đã nhận là ngang thì lệch dọc tới 60px vẫn đánh dấu đã khám. Cuộn dọc không bị nhầm. | Lưu ý | Bác sĩ thử trên máy thật; nếu vướng thì siết góc trong `src/lib/vuot.js` (liên quan #17). | Giao diện |
| 31 | Bé mới tự đặt con trỏ vào ô mã: Safari iPhone có thể không bật bàn phím. | Lưu ý | Bác sĩ thử trên iPhone; nếu không bật thì bỏ tự đặt con trỏ hoặc thêm cách khác. | Giao diện |
| 32 | Ngày sinh không ghi năm mà ra ngày tương lai thì lùi về năm trước, theo luật đã chốt: gõ 0711 khi hôm nay 06/11 ra 364 ngày, không báo lỗi. | Lưu ý | Hỏi bác sĩ có muốn cảnh báo khi tuổi lớn bất thường không (đụng thuật toán, cần bác sĩ chốt). | Thuật toán |
| 33 | Mã chỉ toàn dấu cách: dòng bé ngày trước hiện mã trống thay vì "Chưa có mã"; "Tổng hợp ngày này" in dòng bắt đầu bằng dấu cách. Không mất bé. | Lưu ý | Cắt khoảng trắng khi hiện. | Giao diện |
| 34 | "Chép sang hôm nay" so trùng đúng từng ký tự (dùng nguyên `copyPatientsFrom`): "g01 " không coi là trùng "G01"; bé không mã bị bỏ nếu hôm nay đã có bé không mã cùng phòng; bé ở phòng đã xoá không chép; hai bé trùng mã cùng ngày nguồn đều được chép; thông báo chỉ nêu số bé chép được, không nói số bị bỏ. | Lưu ý | Hỏi bác sĩ có muốn báo số bé bị bỏ. | Thuật toán |
| 35 | Bấm "Chép sang hôm nay" lần nữa sau khi xong thì dòng báo đổi thành "Không có bé nào cần chép", đúng nhưng dễ hiểu lầm. | Lưu ý | Hỏi bác sĩ có muốn đổi chữ báo không. | Giao diện |
| 36 | Lượt khám và tổng hợp nhiều ngày tính mọi bé trong danh sách, kể cả bé chưa đánh dấu đã khám; số dưới ngày ở lịch chỉ tính bé đã khám, nên hai số có thể lệch. | Lưu ý | Hỏi bác sĩ: lượt khám tính mọi bé hay chỉ bé đã khám. | Thuật toán |
| 37 | Dòng bé ngày trước và chi tiết chỉ xem hiện tuổi sẵn theo ngày đó (bảng 16d); khác luật "chỉ tính khi bấm" ở trang hôm nay vì trang này chỉ xem. | Lưu ý | Hỏi bác sĩ có chấp nhận khác biệt này không. | Giao diện |
| 38 | Màn 320px: ô lịch rộng khoảng 41px, dưới 44px vì 7 cột không đủ chỗ; iPhone 15 khoảng 52px. | Lưu ý | Chấp nhận, trừ khi bác sĩ dùng máy 320px. | Giao diện |
| 39 | `scripts/kiem-pham-vi.mjs` so tên file đúng từng chữ nên ghi chú trong tên file ở phiếu làm báo lỗi giả; đã bỏ ghi chú khỏi fileDuocSua của phiếu 9.5. | Đã xử lý (v9.6) | Bài học: phiếu phải ghi đủ file trước khi giao, và không ghi chú trong tên file. Phiếu 9.6 thiếu `tests/merge.test.js` lúc đầu; Điều phối đã bổ sung. | Điều phối |
| 40 | Tổng hợp y lệnh lúc 02:30 ngày 05/11 có tiêu đề "KHÁM SÁNG 05/11/2026" trong khi đầu trang ghi ngày làm việc 04/11; đúng phiếu, tuổi và tiêu đề theo ngày lịch. | Lưu ý | Hỏi bác sĩ. | Thuật toán |
| 41 | Bé ghi 02:30 ngày 05/11 hiện tuổi hơn bé ghi 14:00 ngày 04/11 một ngày khi xem lại ngày trước (tính theo ngày lịch lúc tạo). | Lưu ý | Lưu ý khi đọc tuổi bé ghi sau nửa đêm. | Thuật toán |
| 42 | Bé không mã sau "Chép sang": thẻ gốc vẫn hiện "Chép sang", chip "Chưa chép" không giảm, bản chép là thẻ riêng; bấm lại bị chặn, không nhân đôi. | Lưu ý | Đề xuất nhận ra bản chép qua `copiedFrom`. | Thuật toán |
| 43 | `copyPatientsFrom` so mã đúng từng ký tự, `chepMotBe` bỏ khoảng trắng và không phân biệt hoa thường; hai nút có thể xử lý khác nhau với 'g01' và 'G01'. | Lưu ý | Hỏi bác sĩ có thống nhất không. | Thuật toán |
| 44 | Phòng đã xoá trong giao tour hiện tên phòng, không có chữ "đã xoá". | Lưu ý | Hỏi bác sĩ có muốn ghi "đã xoá" cạnh tên phòng không. | Giao diện |
| 45 | Hai bé cùng phòng + mã mà một bên để trống ngày sinh vẫn ghép; mức cân có thể sai nếu là hai bé khác nhau. | Lưu ý | Lưu ý; giao diện đã ghi "Ghép theo phòng và mã". | Thuật toán |
| 46 | Thẻ 2 ngày không có vuốt đã khám; dùng "Hoàn tất khám" trong chi tiết. | Lưu ý | Lưu ý. | Giao diện |
| 47 | Giao tour: bé mới vào hôm nay sau mốc, chưa có việc, nằm trong nhóm "BÉ ỔN ĐỊNH", kèm chữ "mới vào hôm nay". Tên nhóm có thể gây hiểu nhầm về tình trạng bé. | Lưu ý | Hỏi bác sĩ có muốn tách nhóm riêng "Bé mới hôm nay" không. | Thuật toán |
| 48 | Phòng bị khoá vì có bé ở ngày SAU hôm nay (dữ liệu gộp) nhưng danh sách hôm nay không hiện bé nào; nhãn "hôm nay còn 1 bé" dễ khó hiểu. | Lưu ý | Lưu ý, chưa sửa. | Giao diện |
| 49 | Xoá 2 phòng liên tiếp: Hoàn tác chỉ trả phòng xoá sau cùng; bé của phòng xoá trước vẫn xem được ở Lịch Khám. | Lưu ý | Lưu ý, chưa sửa. | Giao diện |
| 50 | Xoá phòng, thêm phòng mới trong 6 giây rồi Hoàn tác: hai phòng cùng thứ tự, vị trí giữa hai phòng không xác định. | Lỗi nhỏ | Đề xuất khôi phục với thứ tự mới. | Thuật toán |
| 51 | Nhóm phòng đã xoá ghi "(đã xoá)" ở danh sách hôm nay nhưng Tổng hợp y lệnh chỉ ghi tên phòng. | Lưu ý | Lưu ý, chưa sửa. | Giao diện |
| 52 | Bảng 21D (khi gõ việc) không vẽ hàng chip khu; lời bác sĩ bảo giữ hàng chip như app hiện nay. | Lưu ý | Giữ như app; bác sĩ xác nhận. | Giao diện |
| 53 | Đáy tab Việc: bản vẽ ghi ô "Thêm việc…" và nút chữ "Thêm"; app là ô "Ghi việc cần làm…" và nút tròn "+" (v9.3 đã duyệt). | Lưu ý | Giữ app; bác sĩ xác nhận. | Giao diện |
| 54 | Bảng 21A (2 ngày) ghi dòng ngày "Thứ Hai, 09/11 · Đã xong 2/6"; app ghi "Hôm qua 08/11 và hôm nay 09/11" khi bật 2 ngày. | Lưu ý | Giữ chữ của app; bác sĩ xác nhận. | Giao diện |
| 55 | Đợt tinh gọn nút iPhone mức 2 chưa thử trên iPhone thật (cử chỉ, bàn phím, bảng "…", tai thỏ chưa tính). Ảnh chuẩn đợt này chưa lưu. | Lưu ý | Bác sĩ thử trên iPhone và duyệt ảnh; nếu vướng thì giao phiếu chỉnh. | Giao diện |
| 56 | `src/lib/tong-hop.js` (tổng hợp nhiều ngày) còn dòng "Tuổi thai ghi là tuổi thai hiệu chỉnh của từng ngày."; bản một ngày đã bỏ dòng này ở 22/11/2026. | Đã xong | Bác sĩ quyết 23/11/2026: bỏ luôn. Đã bỏ, npm test 304/304, Kiểm thử ĐẠT. | Thuật toán |
| 57 | Nút "đã nhập máy" trên dòng bé chưa có ở chế độ 2 ngày (`src/components/KhamHaiNgay.jsx`). | Đã xong | Bác sĩ quyết 23/11/2026: có. Đã thêm trên thẻ có dòng hôm nay (chỉ ghi vào dòng hôm nay), Kiểm thử ĐẠT. | Giao diện |
| 58 | Nhãn mới VIP, G, ST, MT nằm trong hàng nhãn vuốt ngang trên iPhone; phải vuốt mới thấy đủ. | Lưu ý | Bác sĩ thử trên iPhone; nếu khó thấy thì đổi cách xếp hàng nhãn. | Giao diện |
| 59 | Chưa thử trên iPhone thật. Bảng trượt bàn phím (22/11) mới kiểm bằng giả lập WebKit (mô phỏng, `scripts/gia-lap-iphone.mjs`); cú kéo bằng ngón tay chưa giả lập được. | Lưu ý | Bác sĩ thử trên iPhone: gõ trong chi tiết bé, chi tiết việc, tổng hợp; xem bảng có sát đáy và ô gõ có hiện không. | Giao diện |
| 60 | Ảnh chuẩn đợt 22/11 chưa lưu. | Đã xong | Bác sĩ duyệt ảnh 23/11/2026; đã lưu ảnh chuẩn bằng `--luu-chuan`. | Giao diện |
| 61 | Thanh thêm việc iPhone đã đổi thành thanh nổi bo tròn (23/11/2026). Chưa thử trên iPhone và Safari thật, vuốt và Hoàn tác trên WebKit chưa kiểm. Bác sĩ duyệt ảnh 23/11/2026, đã lưu ảnh chuẩn. | Lưu ý | Bác sĩ thử trên iPhone (thanh nổi, bàn phím, Hoàn tác trên thanh); vướng thì giao phiếu chỉnh. | Giao diện |
| 62 | Thanh kính mờ và chạm 2 lần chip máy tính (đợt 23/11 (2)) chưa thử trên iPhone và Safari thật: độ mờ (blur) của thanh trong app (25/11: trang thử riêng đã nhoè trên iPhone, app đã đổi sang mức Trong), chạm 2 lần bằng ngón tay, và nhánh dự phòng khi máy không hỗ trợ blur. | Lưu ý | Bác sĩ thử trên iPhone: thanh có làm mờ phần danh sách phía sau không, chạm 2 lần chip máy tính có mở chi tiết không; vướng thì giao phiếu chỉnh. | Giao diện |
| 63 | Bàn phím ngoài: chạm 2 lần chip máy tính bằng Enter cần hai lần Enter nhanh mới mở chi tiết việc. Vẫn mở được bằng cách chạm dòng việc. | Lưu ý | Chấp nhận; nếu bác sĩ dùng bàn phím ngoài thì hỏi lại có muốn một lần Enter không. | Giao diện |
| 64 | Bỏ nhãn MT khi việc đang bật "đã nhập máy": cờ `daNhapMay` vẫn nằm trong dữ liệu nhưng không hiện nữa. | Lưu ý | Hỏi bác sĩ: khi bỏ nhãn MT thì cờ có cần tắt theo không. | Thuật toán |
| 65 | `batTatDaNhapMay` trong `src/lib/actions.js` không còn ai gọi (mã thừa sau đợt 23/11 (2)). | Lưu ý | Đề xuất xoá hàm này; chờ bác sĩ đồng ý rồi mới làm. | Thuật toán |

## 08/12/2026 — Rust giai đoạn 1: phần tính toán chuyển sang Rust (bác sĩ duyệt kế hoạch 08/12/2026)

Phiếu: `doi-agent/phieu-viec/2026-12-08-rust-giai-doan-1.json`, nhánh `rust-giai-doan-1` (7 đợt). `cargo test` 28/28, `npm test` 368/368, phạm vi đạt.

- **Bác sĩ thấy gì đổi:** không có gì. Link, giao diện, dữ liệu trong máy và file sao lưu giữ nguyên.
- **Bên trong:** ngày tháng, tuần tuổi, viết tắt, gộp sao lưu, việc/lịch/phòng/thứ tự bé, tổng hợp nhiều ngày, xem 2 ngày, giao tour và tab Giờ tính bằng Rust (`rust/src/*.rs`), chạy trong trình duyệt qua tệp `.wasm` (463 KB, nén khi tải khoảng 177 KB, lưu sẵn để dùng khi mất mạng).
- **Kiểm:** so từng kết quả bản Rust với bản JavaScript cũ trên 1.201.053 đầu vào ngẫu nhiên: không lệch. Bản dựng mở được khi có mạng và mất mạng, không lỗi. Bộ chụp giao diện đạt; so ảnh bằng Python (máy thiếu `sharp`): 194/195 ảnh khớp, 1 ảnh (`iphone-hoan-tac-tren-o-them`) chỉ lệch vị trí cuộn một dòng, cùng cảnh bản tối khớp. 6 ảnh chuẩn cũ từ v9.1 không còn được chụp (không liên quan).
- **Lưu ý:** `scripts/dung-thu.mjs` chưa nạp được `.wasm`; chụp giao diện bằng `npm run build` rồi chụp `dist`.
- **Chưa kiểm:** iPhone và Safari thật.

## 26/11/2026 — Tab Giờ: rà soát bằng skill frontend-design, chỉnh nhẹ 5 điểm (bác sĩ duyệt ảnh 26/11/2026, đã lưu ảnh chuẩn bằng `--luu-chuan`; chưa đẩy)

Phiếu: `doi-agent/phieu-viec/2026-11-26-ra-soat-gio-frontend-design.json`, nhánh `ra-soat-gio`. `npm test` 368/368, dựng đạt, phạm vi đạt, bộ chụp giao diện đạt.

- **Bác sĩ thấy gì đổi:** ô "Cách mỗi [ ] phút" nhỏ nằm trong câu; dòng đọc lại một câu ngắn; danh sách ghi giờ đầu + "đến hh:mm" nhỏ, tên bác sĩ thẳng hàng mã bé; giờ lẻ nhãn "Thêm giờ", gợi ý một dòng; báo "Không trùng" bỏ khung viền, có chấm xanh; ô bác sĩ có nhãn "Ai dùng (không bắt buộc)".
- **Quyết định đổi:** màu báo "Không trùng" (mục Tab Giờ số 5 trong `QUYET_DINH_DA_CHOT.md`).
- **Bài học:** đợt bước nhảy/giờ lẻ làm mà chưa nạp skill frontend-design như `CLAUDE.md` yêu cầu; từ nay việc giao diện nạp skill trước khi làm.
- **Chưa kiểm:** iPhone và Safari thật.

## 26/11/2026 — Tab Giờ: khoảng giờ có bước nhảy, thêm Giờ lẻ (bác sĩ duyệt ảnh 26/11/2026, đã lưu ảnh chuẩn bằng `--luu-chuan`; chưa đẩy)

Phiếu: `doi-agent/phieu-viec/2026-11-26-khoang-gio-buoc-nhay.json`, nhánh `o-gio-nho` (chung đợt với ô giờ thu nhỏ). `npm test` 368/368, dựng đạt, phạm vi đạt, bộ chụp giao diện đạt.

- **Bác sĩ thấy gì đổi:** bảng "Giờ người khác dùng" có nút chọn Khoảng giờ / Giờ lẻ. Khoảng giờ có ô "Cách mỗi (phút)": để trống là liền, gõ 5 là chỉ tính 09h05, 09h10… Dòng đọc lại các giờ sẽ ghi; nút "Lưu 4 giờ cách 5 phút". Giờ lẻ: gõ 4 số tự thêm thành nút nhỏ có ×. Danh sách ghi "Cách 5 phút · 4 giờ"; thanh giờ có khung nét đứt và vạch từng giờ.
- **Dữ liệu:** dòng gio_may 'khoang' thêm trường thường `buoc` (2–60), không db.version mới; khoảng cũ không có `buoc` vẫn là liền. Giờ lẻ = dòng khoảng tu = den. Giờ cuối chốt đúng bước khi lưu.
- **Lưu ý:** file sao lưu có `buoc` nhập vào bản app cũ thì bản cũ coi cả khoảng là đã dùng (chỉ báo trùng nhiều hơn).
- **Chưa kiểm:** iPhone và Safari thật.

## 26/11/2026 — Chi tiết bé: ô giờ thu nhỏ đều 81% (bác sĩ duyệt ảnh 26/11/2026, đã lưu ảnh chuẩn bằng `--luu-chuan`; chưa đẩy)

Phiếu: `doi-agent/phieu-viec/2026-11-26-o-gio-chi-tiet-nho.json`, nhánh `o-gio-nho`. `npm test` 361/361, dựng đạt, phạm vi đạt, bộ chụp giao diện đạt.

- **Bác sĩ thấy gì đổi:** ô giờ ở đầu chi tiết bé giữ hình dạng cũ, nhỏ đều còn 78×36px (trước 96×44); ô mã/tên dài thêm về bên phải. Dòng bé, tab Giờ, 2 ngày không đổi.
- **Cách làm:** thu nhỏ bằng `transform: scale(.8125)`, chữ thật vẫn 16px (iPhone không phóng to), vùng chạm vẫn ≥44px. Lần đầu làm ô cao 28px khác tỷ lệ; bác sĩ bảo giữ tỷ lệ cũ nên đổi cách.
- **Chưa kiểm:** iPhone và Safari thật.

## 26/11/2026 — Tab Giờ đợt 3: ô giờ ở tab Khám (bác sĩ duyệt ảnh 26/11/2026, đã lưu ảnh chuẩn đợt 2 và 3 bằng `--luu-chuan`; chưa đẩy)

Phiếu: `doi-agent/phieu-viec/2026-11-26-tab-gio-dot3-kham.json`. Bác sĩ duyệt ảnh đợt 2 ngày 26/11/2026 (chưa lưu ảnh chuẩn, để lưu chung sau đợt 3). `npm test` 361/361, dựng đạt, phạm vi đạt, bộ chụp giao diện đạt, Kiểm thử độc lập ĐẠT (sau 1 vòng sửa).

- **Bác sĩ thấy gì đổi:** dòng bé có ô giờ ngay sau mã (trống: đồng hồ chuông; trùng: đỏ); chi tiết bé có ô giờ bên trái chip phòng; 2 ngày chỉ hiện chữ giờ. Trùng thì hỏi Sửa lại / Giữ giờ cũ / Vẫn lưu. Dòng bé cao hơn khoảng 10px.
- **Đã sửa sau Kiểm thử:** vào ô rồi bấm Hoàn tác, ô vẫn giữ giờ cũ và rời ô ghi lại (huỷ Hoàn tác). Nay ô theo giờ mới, chưa gõ thì không ghi. Tab Giờ: gõ nhanh ngay sau chạm không bị bôi đè.
- **Lưu ý mức thấp (chưa sửa):** sau Giữ giờ cũ / Vẫn lưu con trỏ bàn phím về đầu trang; viền nét đứt của ô trống mờ (1,8:1), đồng hồ vẫn rõ; bé bị xoá ở máy khác lúc đang gõ sai thì thấy câu "Giờ chưa đúng".
- **Chưa kiểm:** iPhone và Safari thật (bôi đen, bàn phím số, vuốt từ ô giờ), so ảnh chuẩn.

## 26/11/2026 — Tab Giờ đợt 2: màn hình tab Giờ (ảnh chờ bác sĩ duyệt, chưa đẩy)

Phiếu: `doi-agent/phieu-viec/2026-11-26-tab-gio-dot2-man-hinh.json`. `npm test` 358/358, dựng đạt, phạm vi đạt, bộ chụp giao diện đạt (chưa lưu ảnh chuẩn), Kiểm thử độc lập ĐẠT.

- **Bác sĩ thấy gì đổi:** tab thứ ba "Giờ": thanh giờ, Chọn giờ nhanh, danh sách Trong ngày, bảng giờ người khác dùng, bảng giờ của một bé. Tab Việc và Khám chỉ khác hàng tab (thêm nút Giờ; ở 320 nút "Về hôm nay" dịch 7px).
- **Khác bản thử lần 6:** chữ bác sĩ trên thanh giờ nằm trên vạch; mã khác chưa có giờ có dòng ở cuối "Trong ngày" để điền hoặc xoá; điền không được thì báo ở thanh dưới.
- **Tương phản đo thật:** mọi chữ ≥4,5:1 (thấp nhất 4,73), sáng và tối, 393 / 320 / PC.
- **Chưa kiểm:** iPhone và Safari thật (bàn phím số), PWA; so ảnh chuẩn (không có sharp).
- **Biết trước:** "Điền n giờ vào tab Khám" đã ghi vào bé nhưng tab Khám chưa hiện giờ (đợt 3). Bàn phím số iPhone gõ 815, không gõ được 8h15. Tên bác sĩ dài bị cắt "…" ở dòng Trong ngày, xem đủ khi chạm.

## 26/11/2026 — Tab Giờ đợt 1: dữ liệu và luật giờ nhập máy (chưa có màn hình, chưa đẩy)

Phiếu: `doi-agent/phieu-viec/2026-11-25-tab-gio-dot1-du-lieu.json` (bác sĩ duyệt 25/11/2026). `npm test` 350/350, dựng đạt, Kiểm thử ĐẠT.

- **Bác sĩ thấy gì đổi:** chưa có gì trên màn hình; so điểm ảnh 5 màn hình giữa bản cũ và bản mới, 0 điểm lệch.
- **Dữ liệu:** thêm `db.version(3)` với bảng `gio_may` (khoảng giờ người khác dùng, mã giường ngoài tab Khám), không `.upgrade()`; bé có thêm trường thường `gioNhap`, `gioKham`. Phiên bản 1 và 2 nguyên chữ; `BACKUP_VERSION` vẫn 1.
- **Luật:** `src/lib/gio.js` (hàm thuần), đối chiếu 20.000 ca ngẫu nhiên với bản viết độc lập, 0 lệch. Thao tác ghi ở mục "Giờ nhập máy" của `src/lib/actions.js`.
- **Đã thử bằng hai bản dựng thật (Chromium, WebKit):** nâng cấp giữ nguyên từng dòng; lùi về bản cũ vẫn mở và ghi được, mở lại bản mới còn đủ giờ; sao lưu cũ sang mới và mới sang cũ đều nhập được, bản cũ bỏ qua bảng `gio_may`.
- **Chưa kiểm:** iPhone thật, PWA có service worker, hai máy thật cùng sửa một bé, thư mục OneDrive trên PC.
- **Nhớ cho đợt 2:** `loiGio`, `phanBoGio` ném lỗi nếu truyền null; `dongGio` ném lỗi nếu truyền thứ không phải mảng.
## 25/11/2026 — Đợt 25/11: thanh kính mờ mức "Trong" (đã duyệt ảnh)

Phiếu: `doi-agent/phieu-viec/2026-11-25-kinh-mo-muc-trong.json`. Bác sĩ chọn mức trên trang thử mở bằng iPhone thật (thấy nhoè), duyệt ảnh 25/11/2026; `npm test` 316/316, bộ chụp giao diện đạt, Kiểm thử ĐẠT.

- **Nguyên nhân trước đây không thấy kính:** nền thanh 72% và ô nhập 90% quá đặc, chỉ lọt khoảng 3% qua ô nhập. Đợt 23/11 (2) chưa từng kiểm được nhoè trên lõi Safari (Playwright WebKit trên Windows không vẽ backdrop-filter).
- **Bác sĩ thấy gì đổi:** thanh "Ghi việc cần làm…" lúc thu gọn trong hơn, việc phía sau hiện mờ qua thanh và ô nhập; chữ gợi ý đậm hơn. Lúc gõ giữ độ đặc như đã duyệt 23/11.
- **Kỹ thuật (`src/App.css`):** `--glass` .35, `--glassIn` .2, thêm `--glassMo` .88 (lớp chồng khi bung, tổng ≈ .92); nhoè 8px lúc thu gọn, 18px lúc bung; chữ gợi ý màu `--muted` (tương phản thấp nhất đo trên Chromium: sáng 5,48, tối 5,29).
- **Chưa kiểm:** app thật trên iPhone sau khi đẩy.

## 23/11/2026 — Đợt 23/11 (2): thanh kính mờ, chip máy tính chạm 2 lần (đã duyệt ảnh)

Phiếu: `doi-agent/phieu-viec/2026-11-23-kinh-mo-chip-may-tinh.json`. Bác sĩ duyệt cả kế hoạch 23/11/2026 (5 điểm, xem `doi-agent/QUYET_DINH_DA_CHOT.md` mục cuối). Bác sĩ duyệt ảnh 23/11/2026; đã lưu ảnh chuẩn; `npm test` 316/316. Đã commit trên máy; đẩy lên `main` khi bác sĩ nói "đẩy".

- **Bác sĩ thấy gì đổi:**
  - Trên iPhone, thanh "Ghi việc cần làm…" thành thanh kính mờ đè lên danh sách việc: danh sách cuộn phía sau và hiện mờ qua thanh. Cuối danh sách có khoảng trống để việc cuối cuộn lên trên thanh. Khi bung ra, lớp kính thứ hai làm bảng đặc hơn để chip và nhãn đọc rõ. Thanh Hoàn tác vẫn nằm ngay trên thanh.
  - Hai hàng chip (khu và nhãn) trong thanh tràn sát mép bo tròn khi vuốt. Lúc chưa vuốt, chip đầu thẳng hàng với ô nhập. Chip khu trong thanh cao 44px, chữ 13px, dạng viên, cùng cỡ với chip nhãn.
  - Việc có nhãn MT có nút máy tính bấm được ngay trên dòng việc. Chạm 1 lần: bật "đã nhập máy" (xanh dương nhạt, viền xanh). Đã bật thì chạm 1 lần không làm gì. Chạm 2 lần nhanh: mở chi tiết việc có công tắc "Đã nhập máy" để tắt. Chạm phần còn lại của dòng như cũ.
  - Tab Khám: nút máy tính ở dòng bé (cả chế độ 1 ngày và 2 ngày) làm đúng như trên; chạm 2 lần mở chi tiết bé có công tắc "Đã nhập máy".
  - Dời việc sang hôm nay: dấu không đi theo việc. Hoàn tác thì trả lại dấu cũ.
- **Kỹ thuật:**
  - `src/App.css` `.task-form-ph`: nền `--glass` (token mới, sáng và tối đều bán trong suốt), blur 18px, bão hoà 160%; máy không hỗ trợ thì `@supports` về nền `--surface`. `.mo` thêm một lớp kính (~0,92) cho bảng bung ra. Ô nhập dùng `--glassIn`. Danh sách có đệm dưới bằng `--tf-cao` + 12px (`src/components/Tasks.jsx`).
  - Dữ liệu: trường mới `daNhapMay` (true/false) trên việc, ghi qua `setViecDaNhapMay` (`src/lib/actions.js`) có `updatedAt`. Không đổi `db.version(1)`, không đổi định dạng sao lưu; gộp theo `updatedAt`.
  - Dời việc sang hôm nay (`doiViecSangHomNay`) bỏ dấu qua `phanDoiNgayViec`; Hoàn tác (`hoanTacDoiViec`) trả dấu qua `phanHoanTacDoiNgay` (`src/lib/viec.js`).
  - Chạm 1 / 2 lần: hàm thuần `taoChamHaiLan` trong `src/lib/cham-hai-lan.js` (cửa sổ 350ms), hook `useChamMay` trong `src/hooks.js`. Nút: `ChipMayViec` (`src/components/Tasks.jsx`) và `NutMayBe` (`src/components/Exam.jsx`, dùng cả ở `src/components/KhamHaiNgay.jsx`). Công tắc `CongTacMay` (`src/components/ui.jsx`) trong chi tiết việc (chỉ việc có MT) và chi tiết bé.
  - `batTatDaNhapMay` (`src/lib/actions.js`) không còn ai gọi.
- **Kết quả kiểm:** `npm test` 316/316. Script chụp giao diện ĐẠT. Giả lập WebKit (`scripts/gia-lap-iphone.mjs`) ĐẠT. Kiểm thử độc lập ĐẠT.
- **Ghi chú nhỏ từ kiểm thử (mức thấp):** phím Enter trên bàn phím ngoài cần hai lần nhanh để mở chi tiết việc (#63); cờ `daNhapMay` còn trong dữ liệu khi bỏ nhãn MT (#64); `batTatDaNhapMay` thừa (#65). Chưa đưa vào bảng: vuốt bắt đầu đúng trên chip không vuốt được dòng; trình đọc màn hình đọc trạng thái hai lần (aria-label và aria-pressed).
- **Chưa kiểm:** iPhone và Safari thật: độ mờ của thanh, chạm 2 lần bằng ngón tay (cửa sổ 350ms), nhánh dự phòng khi máy không hỗ trợ blur.
- **Chưa làm:** ảnh chuẩn chưa lưu, chờ bác sĩ duyệt ảnh rồi mới chạy `--luu-chuan`. Bộ ảnh đã lưu của đợt thanh nổi (23/11, đợt 1) không còn khớp thanh kính mờ.

## 23/11/2026 — Thanh thêm việc nổi bo tròn (đã duyệt ảnh)

Phiếu: `doi-agent/phieu-viec/2026-11-23-thanh-them-viec-noi.json`. Bác sĩ yêu cầu 23/11/2026, kèm ảnh mẫu thanh nổi kiểu iOS. Bác sĩ duyệt ảnh 23/11/2026; đã lưu ảnh chuẩn; `npm test` 304/304. Đã commit trên máy; đẩy lên `main` khi bác sĩ nói "đẩy".

- **Bác sĩ thấy gì đổi:**
  - Trên iPhone, thanh "Ghi việc cần làm…" và nút "+" ở đáy tab Việc thành thanh nổi: cách mép trái, phải và đáy, hai đầu bo tròn, viền mảnh, bóng nhẹ.
  - Khi bàn phím mở hoặc khi bung ra (chọn khu, nhãn), bảng nhập bo tròn cả bốn góc, cách mép và bàn phím 8px.
  - Thanh Hoàn tác vẫn nằm ngay trên thanh thêm việc, không che ô gõ.
  - Chức năng không đổi.
- **Kỹ thuật:**
  - `src/App.css` `.task-form-ph`: lề 0 12px calc(8px + vùng an toàn đáy), đệm 8px, bo 30px, nền `--surface`, viền 1px `--line`, bóng `0 6px 20px rgba(0,0,0,.10)` (bản tối `.45`), `overflow: hidden`. `.mo` bo 24px. `.kb` lề 0 8px 8px, bo 24px. Chuyển đổi bo và đệm 0,18 giây chỉ khi máy không bật giảm chuyển động. Hàng chip có lề phải 12px để kết thúc trong khung.
  - `src/components/Tasks.jsx`: `--tf-cao` tính cả lề đáy của form, đo lại khi bàn phím mở hoặc đóng.
  - `scripts/chup-giao-dien.mjs`: kiểm bàn phím giả mong khoảng cách 8px.
- **Kết quả kiểm:** `npm test` 304/304. Script chụp giao diện ĐẠT. Kiểm thử độc lập ĐẠT: hình học, vùng chạm 44px, hàng chip cuộn và chip cuối tới được, không tràn ngang ở 320px và 390px, vị trí thanh Hoàn tác có và không có bàn phím, giảm chuyển động.
- **Chưa kiểm:** iPhone và Safari thật. Vuốt xoá và Hoàn tác trên WebKit (Playwright WebKit không có cử chỉ chạm). Bóng ở bản tối gần như không thấy; viền tách thanh khỏi nền.
- **Chưa làm:** ảnh chuẩn chưa lưu. Chỉ lưu bằng `--luu-chuan` sau khi bác sĩ duyệt ảnh.

## 23/11/2026 — Đợt 22/11: bảng trượt bàn phím iPhone, nhãn mới, chép phòng (đã duyệt ảnh)

Phiếu: `doi-agent/phieu-viec/2026-11-22-bang-truot-ban-phim-iphone.json`. Bác sĩ duyệt 22/11/2026 (6 điểm, xem `doi-agent/QUYET_DINH_DA_CHOT.md` mục cuối). Bác sĩ duyệt ảnh 23/11/2026; đã lưu ảnh chuẩn; `npm test` 304/304. Đã commit trên máy; đẩy lên `main` khi bác sĩ nói "đẩy".

- **Bác sĩ thấy gì đổi:**
  - Trên iPhone, bảng dưới không còn kẹt khi bàn phím đóng. Ô đang gõ được cuộn vào vùng thấy.
  - Thẻ "Quản lý phòng" có nút X để đóng.
  - Ô thêm việc có nhãn VIP, G, ST, MT (MT là biểu tượng máy tính, không có chữ). Trên iPhone hàng nhãn vuốt ngang.
  - Khu PS-PM tách thành PS và PM. Việc cũ vẫn ở PS-PM, hiện như khu cũ.
  - Dòng bé có nút máy tính "đã nhập máy" bên trái "Còn n việc". Dấu không mang sang ngày sau.
  - Màn xem ngày trước: nút "Chép sang hôm nay" cho từng phòng. Chép bé, ghi chú và mọi việc (kể cả việc đã xong). Có Hoàn tác 6 giây.
  - Tổng hợp y lệnh: dòng đầu "KHÁM SÁNG dd/mm/yyyy", bỏ chữ "Y LỆNH", bỏ dòng "Tuổi thai ghi là…" và dòng "Còn n việc". Phòng có từ 2 bé thì đánh số 1., 2.
  - Viết tắt `/t` ra giờ HH:mm (có sẵn, không sửa được).
- **Kỹ thuật:**
  - `khungBanPhim` (`src/hooks.js`): bàn phím chỉ coi là mở khi phần bị che lớn hơn 80px. `veDinhTrang()` gỡ vị trí khi đóng. `Sheet` (`src/components/ui.jsx`): `khoaCuon` ghim body, overscroll contain.
  - Chép phòng: `chepPhongSangHomNay`, `hoanTacChepPhong` (`src/lib/actions.js`); luật `phongDichChep`, `lapKeHoachChepPhong` (`src/lib/phong.js`).
  - Thêm trường `daNhapMay` (trường thường). Không đổi `db.version(1)`, không đổi định dạng sao lưu (`BACKUP_VERSION` vẫn 1).
  - Giả lập: `scripts/gia-lap-iphone.mjs` (WebKit, mô phỏng, không phải iPhone thật). Bản cũ tái hiện được lỗi: ô gõ bị che, bảng lệch 120px. Bản mới lệch 0. Bài kiểm: `tests/ban-phim.test.js`.
- **Kết quả kiểm:** `npm test` đạt 302/302. Kiểm thử độc lập đạt (theo phiếu).
- **Chưa làm:** ảnh chuẩn chưa lưu, chờ bác sĩ duyệt ảnh. Chưa thử trên iPhone thật. Bổ sung 23/11/2026 theo bác sĩ: nút máy tính có cả ở chế độ 2 ngày; tổng hợp nhiều ngày bỏ dòng "Tuổi thai ghi là…" (npm test 304/304, Kiểm thử ĐẠT).

## 14/11/2026 — Dọn mã (4 đợt) và chép ghi chú khi lấy danh sách

Phiếu: `doi-agent/phieu-viec/2026-11-14-don-ma-va-chep-ghi-chu.json`. Nhánh `don-ma-va-chep-ghi-chu`, chưa đẩy lên `main`. Một phiên Claude làm trực tiếp (không gọi đội agent).

- **Bác sĩ thấy gì đổi:** ở tab Khám, "Lấy danh sách hôm qua", "Chép sang hôm nay" và "Chép sang" nay chép luôn ghi chú của bé. Dòng phụ ghi "Chép n bé, ghi chú và việc chưa xong." Ngoài ra giao diện không đổi.
- **Đợt 1, bỏ phần thừa:** xoá `Sun`, `Moon`, `PRI_LEVELS` (`ui.jsx`), `todayStr` (`db.js`), tham số `compact` của `ExamActions`. Hàm `alive` (viết lại ở 5 tệp) về một chỗ: `src/lib/chung.js`. `giuConTro` (viết 2 lần) về `ui.jsx`. `dm`/`dmy` (viết ở 2 tệp) dùng `fmtDM`/`fmtDMY` của `dates.js`.
- **Đợt 2, gom phần lặp:** `useChamHaiLan` (chạm 2 lần, trước viết 3 lần), `useBaoTam` (câu báo tự tắt, trước viết 3 lần), `useTuLuu` và `useGioMay` chuyển về `src/hooks.js`; `DauChiTietViec`, `ChanChiTietViec` trong `ui.jsx` dùng chung cho chi tiết việc và chi tiết việc của bé; `viecTheoBe` thay hai đoạn xếp việc theo bé.
- **Đợt 3, bớt vòng lặp và bớt đọc dữ liệu:** `useAppData` đọc bé hôm nay một lần (trước hai lần), dựng `todosByPid` trong truy vấn (trước dựng lại mỗi lần vẽ), đếm bé ngày trước của các phòng trống bằng một truy vấn (trước mỗi phòng một truy vấn). `actions.js`: ghi nhiều dòng trong một giao dịch (`ghiMotLuot`); `copyPatientsFrom` đọc việc của mọi bé một lần và tra mã trùng bằng `Set`. Chia nhóm một lượt bằng `nhomTheo` ở thanh khu vực, nhóm việc, danh sách phòng, xem ngày trước, `buildSummary`, `tongHopNhieuNgay`, `ghepHaiNgay`, `soanGiaoTour`. Số đếm ở đầu trang chỉ tính lại khi dữ liệu đổi.
- **Đợt 4, `App.jsx`:** tách hàm thuần `chuDauTrang` và `taoMenuThem`, gom ba bảng dùng chung thành `bangChung`, xếp trạng thái theo nhóm. PC và iPhone vẫn nằm trong `AppChinh` (lý do ghi trong phiếu).
- **Bài kiểm đã sửa:** `tests/luat.test.js` một dòng (chữ dòng phụ "Chép n bé, ghi chú và việc chưa xong."); `scripts/chup-giao-dien.mjs` một chỗ cùng chữ đó. Thêm `tests/chung.test.js` (3 bài). Không nới luật nào.
- **Đã lên app:** bác sĩ đồng ý, đẩy lên `main` ngày 14/11/2026 (commit c26d8b9), GitHub triển khai đạt.
- **Ảnh chuẩn:** bác sĩ duyệt ảnh ngày 14/11/2026, đã lưu lại cả bộ bằng `--luu-chuan`. Bộ này gồm cả giao diện tinh gọn mức 2 của 09/11/2026 (trước đó chưa lưu chuẩn).
- **Chưa làm:** đợt 5 (nâng thư viện) chưa được duyệt. Chưa thử trên iPhone thật.

## 09/11/2026 — Tinh gọn nút iPhone, mức 2
- Phiếu: `doi-agent/phieu-viec/2026-11-09-tinh-gon-nut-iphone-muc-2.json`. Bác sĩ duyệt bản vẽ bảng 20 và 21 ngày 09/11/2026.
- Đã đổi (lời thường):
  1. Đầu trang iPhone: dòng ngày có số tiến độ ("Thứ Hai, 09/11 · Đã xong 2/6"; ở Khám là "Đã khám 1/3"). Bỏ thanh tiến độ.
  2. Đầu trang iPhone còn nút Lịch và nút "…". "/a" và đám mây vào bảng "…". PC giữ "/a" và đám mây.
  3. Bảng "…": tab Khám hôm nay có "Lấy danh sách hôm qua" và "Quản lý phòng". Cả hai tab có "Thư viện viết tắt" và "Sao lưu và cài đặt". Chấm đỏ trên "…" khi nên sao lưu.
  4. Hàng dưới tiêu đề trên iPhone: tab Việc/Khám và nút "2 ngày" bật/tắt cùng một hàng. Thay hàng riêng "Hôm nay / 2 ngày" của v9.6 (chỉ iPhone; PC giữ). Tab Việc xem ngày khác có "Về hôm nay" 52px.
  5. PC không đổi.
- Kỹ thuật: `src/components/MenuThem.jsx` (mới: nút "…" và bảng role="menu"); `src/App.jsx` (nhánh iPhone); `src/components/Exam.jsx` (tách `thongTinLayDanhSach` và `chepDanhSach` để bảng "…" và ExamActions ở PC dùng chung); `src/components/ui.jsx` (DotsIcon, ChepIcon, PhongIcon); `src/App.css`; `tests/luat.test.js` (bài mức 2); `scripts/chup-giao-dien.mjs`; `doi-agent/BAN_DO.md`. Không đổi dữ liệu, `db.version` hay định dạng sao lưu.
- Kết quả kiểm: kiểm thử độc lập ĐẠT. `npm test` 260/260 sau khi cập nhật bản đồ. Số đo ở iPhone 393px: tab Việc, đỉnh danh sách (hàng chip khu) 203px → 132px; tab Khám, dòng phòng đầu 302,6px → 132px (chưa tính tai thỏ). PC: 17 ảnh so ảnh chuẩn, không đổi.
- Chưa làm: chưa thử trên iPhone thật. Ảnh chuẩn đợt này CHƯA lưu, chờ bác sĩ duyệt ảnh. Chưa commit, chưa đẩy lên GitHub, chưa đóng zip. Credential helper vẫn tắt (từ 06/11/2026).
- Chờ duyệt mới: #52–#55 (ba điểm khác bản vẽ, và thử trên iPhone thật).

## 09/11/2026 — Xoá được phòng khi hôm nay không còn bé
- Bác sĩ báo không xoá được phòng đã từng có bé. Điều phối tái hiện trên bản 625a8b9. Nguyên nhân: luật cũ đếm bé ở mọi ngày.
- Phiếu: `doi-agent/phieu-viec/2026-11-09-xoa-phong-da-tung-co-be.json`. Bác sĩ duyệt phương án A ngày 09/11/2026.
- Đã đổi (lời thường):
  1. Xoá được phòng khi hôm nay và các ngày sau không còn bé. Bé ngày trước vẫn xem được dưới tên phòng cũ trong Lịch Khám.
  2. Phòng hôm nay còn bé thì nút xoá bị khoá, có nhãn nói rõ số bé.
  3. Phòng hôm nay trống mà có bé ngày trước: hỏi xác nhận, rồi xoá có thanh Hoàn tác 6 giây.
  4. Phòng đã xoá mà có bé hôm nay vẫn hiện trong danh sách hôm nay, ghi "(đã xoá)", không có nút "+".
- Kỹ thuật: `src/lib/phong.js` (mới: `phongXoaDuoc`, `phongHomNay`); `src/lib/actions.js` (`removeRoom(id, homNay)` đếm lại và xoá trong một giao dịch; `khoiPhucRoom`); `src/hooks.js` (`roomUse` chỉ đếm từ hôm nay, `roomUsePast`, `roomsHomNay`); `src/components/Exam.jsx` (RoomManager, RoomList); `src/App.jsx`, `src/App.css`, `scripts/chup-giao-dien.mjs`, `package.json`, `tests/luat.test.js`; tests mới `tests/phong.test.js`. Khi xoá CSDL chỉ đổi dòng phòng (`deleted`, `updatedAt`). Không đổi `db.version` hay định dạng sao lưu.
- Kết quả: kiểm thử độc lập ĐẠT, không vòng sửa nào. `npm test` 256/256. Script chụp ĐẠT 110 ảnh. Quanh mốc 07:00 đúng.
- Lưới an toàn: bé hôm nay ở phòng đã xoá (do gộp sao lưu) vẫn hiện trong danh sách hôm nay (gộp vào `phongHomNay`).
- Chưa kiểm: hộp xác nhận trên Safari iPhone thật; so ảnh chuẩn bỏ qua vì thiếu `sharp`. Bác sĩ duyệt ảnh 09/11/2026; ảnh chuẩn đã lưu.
- Ghi rõ: kể từ 06/11/2026 bác sĩ tắt credential helper, phải được bác sĩ bật lại mới đẩy lên GitHub.
- Chờ duyệt mới: #48–#51 (phòng khoá do bé ngày sau, xoá hai phòng liên tiếp, thứ tự sau Hoàn tác, "(đã xoá)" ở Tổng hợp).

## 06/11/2026 — v9.6 — Ngày làm việc, xem 2 ngày, giao tour
- Phiếu: `doi-agent/phieu-viec/2026-11-06-v9-6-ngay-lam-viec-hai-ngay-giao-tour.json` (đợt 6/6 của v9, đợt cuối; đặc tả `doi-agent/thiet-ke-v9/THIET_KE_V9.md` mục 2, 4, 5, 7, 8, 9). Bác sĩ đã duyệt phiếu 06/11/2026, kèm 4 quyết định.
- Đã đổi (lời thường):
  1. Ngày làm việc: "hôm nay" của tab Việc và tab Khám tính từ mốc 07:00 mặc định, không còn từ 00:00. Ví dụ 02:30 ngày 05/11 vẫn là ngày làm việc 04/11. Đầu trang ghi "Ngày làm việc dd/mm" khi đang trước mốc. Tuổi trên trang hôm nay vẫn theo ngày lịch.
  2. Cài đặt "Ngày làm việc bắt đầu lúc" trong "Sao lưu và cài đặt": 00:00 / 06:00 / 07:00 / 08:00. Mốc lưu riêng trên từng máy, không vào file sao lưu.
  3. Việc: nút gạt "Hôm nay / 2 ngày". Chế độ 2 ngày có khung vàng "Còn từ hôm qua, n việc" (việc chưa xong của ngày làm việc trước). Nút "Dời hết sang hôm nay" có Hoàn tác 6 giây trả đúng ngày cũ; chi tiết việc có "Dời sang hôm nay". Việc ghi trong đêm có giờ: "Ghi lúc 23:40 đêm qua".
  4. Khám: nút gạt "Hôm nay / 2 ngày". Thẻ ghép bé hôm qua và hôm nay theo phòng + mã; chip Tất cả / Mới đêm qua / Còn việc / Chưa chép. Bé mới đêm qua viền vàng, ghi "Vào hh:mm đêm qua" (từ 16:00 hôm qua tới mốc). Bé chỉ có hôm qua viền gạch đứt, có "Chép sang" cho từng bé.
  5. Chi tiết bé ở chế độ 2 ngày có khung gập "Đêm qua, ghi lúc hh:mm" chỉ xem. Ô cân nặng hiện mức tăng/giảm so với hôm qua khi đọc được cả hai cân.
  6. "Tổng hợp giao tour": bốn chip (Bé mới, Việc còn lại, Bé ổn định, Ghi chú mặc định tắt). Chữ đã sửa giữ tới khi bấm "Soạn lại".
  7. Bé sinh sau nửa đêm không bị lùi tuổi: tuổi dòng đã qua tính theo ngày ghi nếu muộn hơn ngày khám. Dữ liệu cũ tạo đúng ngày không đổi kết quả.
  8. Bốn quyết định bác sĩ: mốc không đưa vào sao lưu; "Mới đêm qua" tính từ 16:00; cùng phòng + mã mà khác ngày sinh thì không ghép; việc ghi trước mốc thuộc ngày làm việc trước (theo đặc tả mục 7).
- Kỹ thuật: `src/lib/dates.js` (ngayLamViec, cacNgay: hàm thuần); `src/lib/cai-dat.js` (mốc, chuanHoaMoc); `src/hooks.js` (useNgayLamViec, useMocNgayLamViec, useHaiNgayKham; useToday đã bỏ); `src/lib/clinical.js` (ngayTinhTuoi, tuoiCuaDong; calcAge, parseDob, parseGa không đổi); `src/lib/hai-ngay.js` (mới) và `src/lib/tong-hop.js` cập nhật; `src/lib/actions.js` (datMocNgayLamViec, doiViecSangHomNay, hoanTacDoiViec, chepMotBe; copyPatientsFrom giữ nguyên); `src/components/KhamHaiNgay.jsx`, `GiaoTour.jsx` mới; `Tasks.jsx`, `Exam.jsx`, `KhamNgayTruoc.jsx`, `ui.jsx` (GatHaiNgay), `BackupPanel.jsx`, `App.jsx`, `App.css`, `scripts/chup-giao-dien.mjs` sửa theo; tests mới `tests/ngay-lam-viec.test.js`, `tests/hai-ngay.test.js`; thêm bài trong `tests/clinical.test.js`, `tests/tong-hop.test.js`, `tests/luat.test.js`, `tests/merge.test.js`; ca mới trong `doi-agent/ca-chuan-lam-sang.md`; `package.json` chỉ thêm hai bộ kiểm mới vào lệnh test. Không đổi CSDL, `db.version`, `BACKUP_VERSION`, `backup.js`, `merge.js`, `calcAge`, `parseDob`, `parseGa`, `copyPatientsFrom`.
- Kết quả kiểm: kiểm thử độc lập ĐẠT về chức năng. Một lỗi phạm vi: `tests/merge.test.js` chưa ghi trong phiếu do Điều phối quên, đã bổ sung, không sửa mã (#39). `npm test` 241/241; script chụp ĐẠT 102 ảnh; tính tay 6 ca tuổi và 5 ca cân khớp; dữ liệu tạo từ bản 893da9c mở bằng bản mới không đổi dòng nào; file sao lưu cũ nhập thật qua giao diện được, mốc không đổi; file sao lưu mới không có mốc. Lần giao diện từng bị ngắt do giới hạn sử dụng, đã làm tiếp.
- Lỗi đã lường và đã xử lý: bé sinh sau nửa đêm (`ngayTinhTuoi`) không bị lùi một năm khi xem lại ngày trước.
- Chưa thử trên iPhone thật. So ảnh chuẩn tự động bỏ qua vì thiếu `sharp`; so canvas bằng mắt, không so từng điểm. Bác sĩ duyệt 06/11/2026; ảnh chuẩn 9.6 đã lưu.
- Việc tiếp theo: v9 đã xong cả 6 đợt. Còn các mục "Chờ duyệt" (gồm #40–#47) chờ bác sĩ quyết, và việc thử trên iPhone thật.
- Dọn "Chờ duyệt": #39 đánh dấu đã xử lý (kèm bài học); thêm #40–#46.

## 06/11/2026 — v9.5 — Lịch mới, xem lại ngày trước, tổng hợp nhiều ngày
- Phiếu: `doi-agent/phieu-viec/2026-11-06-v9-5-lich-xem-ngay-truoc-tong-hop.json` (đợt 5/6 của v9; đặc tả `doi-agent/thiet-ke-v9/THIET_KE_V9.md` mục 1.3, 4.3, 5.4, 5.5, 5.6). Bác sĩ đã duyệt 06/11/2026.
- Đã đổi (lời thường):
  1. Tab Việc: lịch ô tròn. Số dưới ngày là việc chưa xong; ngày đã qua còn việc sót thì nền vàng nhạt. Dòng "Còn sót n việc ở các ngày trước" bấm để tới ngày sót gần nhất (ẩn khi hết sót). Có nút "Về hôm nay".
  2. Tab Khám: lịch có số bé đã khám dưới mỗi ngày, và nút gạt "Xem một ngày / Tổng hợp nhiều ngày".
  3. Xem một ngày: chạm ngày trước hôm nay để xem lại danh sách bé ngày đó. Trang này chỉ xem, không thêm bé, không vuốt, không sửa; chạm bé để xem chi tiết chỉ xem. Có "Chép sang hôm nay" và "Tổng hợp ngày này".
  4. Tổng hợp nhiều ngày: chạm ngày đầu rồi ngày cuối, có "Chọn lại" và nút "Xem tổng hợp n ngày". Bảng có hai cách xếp "Theo ngày" và "Theo mã giường", văn bản sửa được, có "Sao chép" và "Soạn lại". Tuổi mỗi dòng tính theo ngày khám của dòng đó.
  5. Bé không có mã không bị ghép với bé khác; bé ở phòng đã xoá vẫn hiện. Lịch trên PC: cột 340px, ô ngày 47×58px (sửa mục chờ #5 cũ).
  6. Bác sĩ đã duyệt, ảnh chuẩn 9.5 đã lưu.
- Kỹ thuật: `src/lib/lich.js` và `src/lib/tong-hop.js` mới (hàm thuần); `src/lib/clinical.js` thêm tuỳ chọn `ngayTruoc` cho `buildSummary` (mặc định không đổi); `src/hooks.js` thêm `useBeKhoang`, `useBeNgay`, `useDaKhamThang` (chỉ đọc, theo chỉ mục `examDate` và `patientId`); `src/components/Lich.jsx` và `src/components/KhamNgayTruoc.jsx` mới; `Tasks.jsx`, `Exam.jsx`, `App.jsx`, `App.css` sửa theo; `tests/lich.test.js` và `tests/tong-hop.test.js` mới; thêm bài trong `tests/clinical.test.js` và `tests/luat.test.js`; `scripts/chup-giao-dien.mjs` thêm phép kiểm và ảnh. Không đổi CSDL, `calcAge`, `parseDob`, `parseGa`, `actions.js` (`copyPatientsFrom` giữ nguyên), `backup.js`, `merge.js`. `package.json` chỉ thêm hai bộ kiểm mới vào lệnh test, không đổi thư viện.
- Kết quả kiểm: kiểm thử độc lập ĐẠT, không vòng sửa nào; `npm test` 163/163 (gồm `tests/lich.test.js`, `tests/tong-hop.test.js`, 35 bài); script chụp ĐẠT 88 ảnh; tính tay 8 nhóm ca tuổi khớp app, gồm qua tháng, qua năm, năm nhuận, lẻ ngày, sinh có năm.
- Chưa thử trên iPhone thật. Chưa kiểm được: sao lưu xuất nhập chưa chạy lại (không đổi file sao lưu); so ảnh chuẩn bị bỏ qua vì máy không có `sharp`. Ảnh chuẩn 9.5 đã lưu sau khi bác sĩ duyệt.
- Việc tiếp theo: đợt 9.6 sau khi bác sĩ duyệt ảnh 9.5 (mốc ngày làm việc 07:00, chế độ 2 ngày, giao tour).
- Dọn "Chờ duyệt": bỏ #5 (đã sửa: cột PC 340px, ô lịch 47×58); thêm #33–#39.

## 06/11/2026 — v9.4 — Khám: nút "+" trên dòng phòng, đã khám bằng vuốt phải, chi tiết bé mới
- Phiếu: `doi-agent/phieu-viec/2026-11-06-v9-4-kham.json` (đợt 4/6 của v9; đặc tả `doi-agent/thiet-ke-v9/THIET_KE_V9.md` mục 3, 5, 9). Bác sĩ đồng ý thêm ngày 06/11/2026: bấm "+" hoặc Enter ở ô thêm việc cũng thay chữ tắt ở cuối.
- Đã đổi (lời thường):
  1. Dòng phòng có nút "+" tròn thay ô gạch đứt "+ Thêm bệnh nhân". Phòng đang thu gọn thì bấm "+" tự mở phòng, thêm bé và mở chi tiết bé.
  2. Dòng bé không còn ô tick và mũi tên. Vuốt phải qua 1/3 là đã khám; đã khám thì chữ nhạt, không gạch ngang, có tích xanh cuối dòng. Chạm 1 lần mở chi tiết. Dòng bé không vuốt trái, không xoá bằng vuốt. Số đo ghi dạng "25w0d, 1850 g", việc của bé hiện thành chữ.
  3. Chi tiết bé làm lại theo bảng 16b: mã giường ở tiêu đề (bé mới tự đặt con trỏ vào ô mã), chip tên phòng, hàng 3 ô Ngày sinh | Tuổi thai | Cân nặng, nút "Tính tuần tuổi" bên trái và ô kết quả (Ngày tuổi, Hiệu chỉnh) bên phải. Vẫn chỉ tính tuổi khi bấm; sửa ngày sinh hoặc tuổi thai thì kết quả cũ mất ngay.
  4. Dòng trạng thái "Chưa khám" + "Hoàn tất khám", hoặc "Đã khám lúc hh:mm" + "Bỏ đánh dấu đã khám" (bé cũ chưa có giờ chỉ ghi "Đã khám"). "Xoá khỏi hôm nay" vẫn hỏi xác nhận.
  5. Nút "Tổng hợp" đổi thành "Tổng hợp y lệnh"; nút trong bảng đổi thành "Soạn lại". Nội dung tổng hợp không đổi.
  6. Gõ "/ctm" rồi bấm "+" hoặc Enter ở ô thêm việc (iPhone, PC) và ô thêm việc của bé thì chữ tắt ở cuối được thay trước khi lưu. Ô tên việc trong bảng chi tiết không đổi.
- Kỹ thuật: `src/lib/viet-tat.js` thêm `moRongKhiGui`; `VietTat.jsx` trả thêm `chot`; `src/lib/vuot.js` thêm `opts.duocTrai` (mặc định true, không đổi hành vi cũ); `ui.jsx` (SwipeRow chỉ vuốt phải khi không có `onDelete`, `TrangThaiXong` nhận nhãn, xoá `CheckBtn`); `Exam.jsx`, `Tasks.jsx`, `HoanTac.jsx`, `App.jsx`, `App.css` sửa theo; `tests/viec.test.js`, `tests/viet-tat.test.js`, `tests/luat.test.js` thêm bài kiểm; `scripts/chup-giao-dien.mjs` thêm phép kiểm và ảnh. Không đổi `clinical.js`, `dates.js`, `db.js`, `actions.js`, `backup.js`, `merge.js`, `package.json`.
- Kết quả kiểm: kiểm thử độc lập ĐẠT, không vòng sửa nào; `npm test` 122/122; script chụp ĐẠT 67 ảnh. Tính tay 6 ca tuổi khớp app (sinh cuối tháng, ngày lẻ tuổi thai, lùi năm). Sửa ngày sinh làm hỏng rồi sửa lại thì kết quả cũ xoá ngay. Dữ liệu bé cũ không đổi khi mở app.
- Agent Giao diện sửa thêm một lỗi: trên PC bấm "Thêm việc" khi hàng gợi ý viết tắt đang hiện thì nút bị trượt.
- Chưa thử trên iPhone thật. Bác sĩ đã duyệt 06/11/2026; ảnh chuẩn 9.4 đã lưu.
- Dọn "Chờ duyệt": bỏ #3 (đã làm); gộp #11 và #20 thành #26; thêm #26–#32 (thanh Hoàn tác đè nút "Xong" trong chi tiết bé, bấm "+" hai lần nhanh, "+" thêm việc liên tiếp rất nhanh, nhãn "Tuổi thai"/"Hiệu chỉnh", lệch dọc khi vuốt phải, bàn phím cho bé mới, ngày sinh lùi năm).
- Việc tiếp theo: đợt 9.5 sau khi bác sĩ duyệt ảnh 9.4 (lịch mới, lịch trong tab Khám, xem ngày trước, tổng hợp nhiều ngày; việc lớn, đụng thuật toán).

## 06/11/2026 — v9.3 — Ô thêm việc 1 dòng, viết tắt và thư viện kiểu mới
- Phiếu: `doi-agent/phieu-viec/2026-11-06-v9-3-o-them-viec-viet-tat.json` (đợt 3/6 của v9; đặc tả `doi-agent/thiet-ke-v9/THIET_KE_V9.md` mục 4.1, 6, 9). Bác sĩ quyết thêm ngày 06/11/2026: thanh "Đã đổi … thành …" giữ 6 giây (thay ~4 giây).
- Đã đổi (lời thường):
  1. Ô thêm việc trên iPhone chỉ còn một dòng: ô tròn "Ghi việc cần làm…" và nút tròn "+". Bỏ ô chọn khu, bỏ chữ "Nhãn (chọn được nhiều):", bỏ nút chữ "Thêm việc". Máy tính giữ form cũ.
  2. Chạm vào ô thì bung hàng chip khu và hàng 5 nút nhãn ngay trên bàn phím. Chạm chip, nhãn hay "+" không làm mất bàn phím. Thêm xong, con trỏ vẫn ở trong ô để gõ tiếp.
  3. Rời ô mà ô trống thì thu lại; lúc đó nhãn về trống và khu về theo chip đang lọc, nên việc sau không mang nhãn hay khu đang bị ẩn. Còn chữ trong ô thì vẫn bung.
  4. Gợi ý viết tắt là hàng chip 44px ngay trên ô gõ, vuốt ngang được; bỏ chữ "Gợi ý (chạm để chèn):". Sau khi thay chữ hiện thanh tối "Đã đổi /key thành nội dung" + "Hoàn tác", giữ 6 giây; bản tối không còn hộp sáng chói.
  5. Thư viện viết tắt: hàng thêm mới có nút tròn "+", ô tìm tròn, dòng đếm "n mục"; bỏ nút bút chì, chạm 2 lần vào dòng để sửa (máy tính nhấp đúp; Tab rồi Enter cũng mở sửa).
  6. Thanh Hoàn tác khi xoá nay nằm ngay trên ô thêm việc, không che; bàn phím iPhone mở thì thanh theo bàn phím.
- Kỹ thuật: `src/hooks.js` thêm `khungBanPhim`, `theoDoiBanPhim`, `useBanPhim` (một chỗ tính bàn phím, `Sheet`, ô thêm việc và thanh Hoàn tác dùng chung); `src/lib/viec.js` thêm `khuMacDinh`, `khiRoiOThemViec` (luật thuần, có bài kiểm); `ui.jsx` thêm `PlusIcon` (xoá hàm bút chì cũ); `Tasks.jsx`, `VietTat.jsx`, `ThuVien.jsx`, `HoanTac.jsx`, `App.jsx`, `App.css` sửa theo; `tests/viec.test.js`, `tests/luat.test.js` thêm bài kiểm. Không đổi CSDL, sao lưu, `actions.js`, `package.json`.
- Kết quả kiểm: kiểm thử độc lập ĐẠT sau 2 vòng sửa; `npm test` 108/108; script chụp ĐẠT 56 ảnh.
  - Vòng 1: thanh Hoàn tác xoá che trọn ô thêm việc; nay nằm ngay trên ô.
  - Vòng 2: chạm "Hoàn tác" khi ô đang bung và trống bị trượt vì ô thu lại ngay dưới ngón tay; nay việc thu lại hoãn tới sau khi nhấc ngón, và script dùng cú chạm thật.
- Chưa thử trên iPhone thật; `visualViewport` giả không phải bàn phím thật. Bác sĩ duyệt giao diện 9.3 ngày 06/11/2026; ảnh chuẩn đã lưu lại.
- Không làm: không hiện dòng chú thích nhỏ dưới hàng nhãn và dưới ô gõ ở bảng 15b và bảng 5 (đặc tả không yêu cầu, chỗ trên bàn phím chật); đã báo bác sĩ.
- Dọn "Chờ duyệt": bỏ #4 (hộp "Đã thay" sáng ở bản tối, đã hết), #15 và #16 (thanh Hoàn tác che ô thêm việc; bàn phím che thanh, đã xử lý); giữ ý còn lại ở #20. Thêm #20–#25.
- Việc tiếp theo: đợt 9.4 (Khám: nút "+" trên dòng phòng, đã khám bằng vuốt phải, chi tiết bé mới) sau khi bác sĩ duyệt ảnh 9.3.

## 06/11/2026 — v9.2 — Cử chỉ mới: vuốt phải xong, vuốt trái xoá, Hoàn tác
- Phiếu: `doi-agent/phieu-viec/2026-11-05-v9-2-cu-chi-moi.json` (đợt 2/6 của v9; bác sĩ duyệt phiếu và cả 4 đề xuất ngày 05/11/2026; đặc tả `doi-agent/thiet-ke-v9/THIET_KE_V9.md`).
- Đã đổi (lời thường):
  1. Việc và việc của bé không còn ô tick đầu dòng; chữ sát lề trái. Vuốt phải qua 1/3 dòng là xong, vuốt trái qua 1/3 là xoá. Dòng trượt theo ngón tay, phía sau lộ nền xanh nhạt (xong) hoặc đỏ phấn (xoá), không chữ; qua mốc nền đậm hơn một nấc. Thả trước mốc thì dòng trượt về.
  2. Việc xong không còn gạch ngang: chữ nhạt, có tích xanh tròn ở cuối dòng, tự xuống cuối nhóm. Vuốt phải trên việc đã xong chỉ nhúc nhích rồi về. Muốn bỏ đánh dấu thì chạm 2 lần mở chi tiết, bấm "Bỏ đánh dấu xong".
  3. Xoá có thanh "Đã xoá: … — Hoàn tác" ở đáy màn hình 6 giây. Có cho vuốt trái, nút "Xoá việc" trong chi tiết (cả việc của bé), thư viện viết tắt và "Xoá việc đã xong" (Hoàn tác trả lại tất cả việc vừa xoá). Khôi phục chữ tắt mà đã có chữ tắt trùng thì không khôi phục và báo.
  4. Chi tiết việc có dòng trạng thái: "Chưa xong" + "Hoàn thành", hoặc "Đã xong lúc hh:mm" + "Bỏ đánh dấu xong"; việc cũ không có giờ chỉ ghi "Đã xong". Bảng cao ~76%, khu vực là hàng chip; chữ "Xoá việc" đỏ dịu.
  5. Việc của bé có chạm 2 lần (bác sĩ đưa lên 9.2): bảng nhỏ sửa tên, trạng thái, xoá. Dùng cả trên máy tính.
  6. Máy tính: rê chuột vào dòng hiện nút thùng rác nền đỏ phấn. Bảng cài đặt có mục "Cử chỉ" 4 dòng; dòng nhắc đổi thành "Vuốt phải: xong · Vuốt trái: xoá · Chạm 2 lần: chi tiết". Dòng BÉ ở tab Khám giữ ô tick tới 9.4 (chỉ thêm ghi giờ khi đánh dấu đã khám).
- Kỹ thuật: `src/lib/vuot.js` và `src/components/HoanTac.jsx` mới; `ui.jsx` (SwipeRow viết lại, thêm `TickOk`, `TrangThaiXong`, ngăn xếp `Sheet`); `actions.js` (`phanDoiXong`, `phanKhoiPhuc`, `khoiPhuc*`, `setPatientDone`, `setTodoText`, `clearDone` trả danh sách id); `viec.js` (`gioXong`); `Tasks.jsx`, `Exam.jsx`, `ThuVien.jsx`, `BackupPanel.jsx`, `App.jsx`, `App.css` sửa theo. `doneAt` là trường thường: không đổi CSDL, `BACKUP_VERSION` (vẫn 1), `merge.js`, `backup.js`. Bài kiểm mới trong `tests/viec.test.js` và `tests/merge.test.js`.
- Kết quả kiểm: kiểm thử độc lập ĐẠT, không vòng sửa nào; `npm test` 100/100; script chụp ĐẠT 45 ảnh; đo an toàn dữ liệu trên bản dựng thật 52/52 đạt (dữ liệu cũ không đổi khi mở app, file sao lưu cũ nhập được, Hoàn tác trả đúng dòng). Chưa thử trên iPhone thật.
- Thay đổi trong script chụp `scripts/chup-giao-dien.mjs`: các phép kiểm kiểu C được thay vì thiết kế đã đổi (không phải bỏ bớt kiểm). Ngưỡng khung ghi chú trong chi tiết việc đổi từ ≥35% xuống ≥30% (bảng cao hơn nhưng thêm chip khu và dòng trạng thái) và thêm điều kiện cao hơn 2 lần mọi ô khác.
- Bác sĩ duyệt giao diện 9.2 ngày 06/11/2026; ảnh chuẩn đã lưu lại. Các điểm cần bác sĩ quyết xem bảng "Chờ duyệt" (#1, #13, #15–#19).
- Việc tiếp theo: đợt 9.3 (ô thêm việc 1 dòng, gợi ý chip trên ô gõ viết tắt, thư viện bỏ bút chì) sau khi bác sĩ duyệt ảnh 9.2.

## 05/11/2026 — v9.1 — Màu nhãn mới, đầu trang 3 nút, bảng Sao lưu và cài đặt
- Phiếu: `doi-agent/phieu-viec/2026-11-05-v9-1-token-dau-trang-cai-dat.json` (đợt 1/6 của v9; thiết kế do bác sĩ duyệt 05/11/2026, đặc tả `doi-agent/thiet-ke-v9/THIET_KE_V9.md`).
- Đã đổi (lời thường):
  1. Đầu trang iPhone còn 3 nút: "/a", đám mây, lịch; nút sáng/tối bỏ (iPhone và PC). Tab Việc/Khám, chip khu, nút trên đầu cao 44px. Chữ tiến độ tab Việc thành "Đã xong x/y".
  2. Nút đám mây mở bảng "Sao lưu và cài đặt": phần sao lưu giữ nguyên chức năng, thêm nút gạt Sáng / Tối / Theo máy (Theo máy đi theo máy và tự đổi). Ai đã chọn sáng hoặc tối từ trước giữ nguyên giao diện; chưa chọn thì Theo máy. Lựa chọn chỉ nằm trên máy, không vào sao lưu.
  3. Màu nhãn NV/BM/CK/HC/XN theo bảng màu mới: nền nhạt, chữ đậm cùng tông, có bản sáng và tối. Huy hiệu nhãn trong dòng tròn 26px; nút chọn nhãn 44px tròn (tắt: viền mảnh, bật: nền nhạt viền đậm); việc đã xong thì nhãn mờ. Việc cũ vẫn hiện số 1–4 và NV tím như trước; chấm đỏ đám mây và cảnh báo không đổi màu.
  4. Chip khu không có việc: chữ nhạt, không ghi số 0; chỉ chip đang chọn có nền xanh.
  5. Chữ iPhone theo thang 5 bậc 20/17/15/13/12 (bỏ cỡ 12,5/13,5/14/18); ô nhập vẫn 16px; PC giữ cỡ cũ.
  6. Dòng nhắc "Chạm 2 lần: chi tiết · Vuốt trái: xoá" chỉ hiện trong 3 lần mở app đầu hoặc khi danh sách của ngày trống.
  7. Bảng trượt lên có thanh kéo nhỏ ở đỉnh (chỉ trang trí), tiêu đề 17px, nút đóng 44px.
  8. Khai báo sẵn màu trạng thái của v9 (tích xong, nền vuốt, nút xoá dịu, dải ngày trước, khoảng ngày) cho cả sáng và tối; chưa dùng, trừ màu chữ chip khu trống.
- Kỹ thuật: `src/lib/cai-dat.js` mới (hàm thuần); `src/hooks.js` thêm `useGiaoDien`, `useLanMoApp`; `ui.jsx` thêm `mauNhan` (`TAG_COLOR` còn trong `viec.js`, giao diện không dùng); biến màu mới trong `App.css`; `BackupPanel.jsx`, `App.jsx`, `Tasks.jsx` sửa theo; `tests/luat.test.js` thêm bài kiểm v9.1. Không đổi CSDL, sao lưu, `actions.js`, `package.json`.
- Sửa nhỏ `scripts/chup-giao-dien.mjs`: chạm vùng trống trước khi mở chi tiết việc "Gọi người nhà giường 12" (Chromium headless nuốt cú chạm đầu sau khi đóng Thư viện viết tắt). Ngoài ra script được cập nhật cho khớp: đổi sáng/tối qua bảng cài đặt, thêm ảnh iPhone cài đặt sáng/tối, kiểm 3 chế độ Sáng/Tối/Theo máy.
- Kết quả kiểm: kiểm thử độc lập ĐẠT, không vòng sửa nào; `npm test` 83/83; script chụp ĐẠT 34 ảnh. Chưa thử trên iPhone thật. So ảnh chuẩn tự động chưa chạy (máy chụp không có `sharp`), đã so bằng mắt. Bác sĩ duyệt giao diện 9.1 ngày 05/11/2026; ảnh chuẩn đã lưu lại bằng `--luu-chuan` (34 ảnh). Các điểm cần bác sĩ quyết xem bảng "Chờ duyệt" (#8–#14).
- Việc tiếp theo: đợt 9.2 (cử chỉ mới) — phiếu `doi-agent/phieu-viec/2026-11-05-v9-2-cu-chi-moi.json` chờ bác sĩ duyệt, chưa sửa mã.

## 05/11/2026 — Đóng gói thiết kế v9 (chưa đổi app)
- Bác sĩ duyệt toàn bộ canvas "Ghi chú Sơ sinh v8 — thiết kế" (25 bảng): bỏ ô tick, vuốt phải/trái 1/3 để xong/xoá (có Hoàn tác), màu nhãn dịu cùng tông, thang chữ 5 bậc, đầu trang 3 nút, Sao lưu và cài đặt (Sáng/Tối/Theo máy, ngày làm việc bắt đầu 07:00), ô thêm việc 1 dòng, Khám có nút + trên dòng phòng và chi tiết bé mới, lịch ô tròn, xem lại ngày trước, tổng hợp nhiều ngày, xem 2 ngày để giao tour.
- Thêm `doi-agent/thiet-ke-v9/` (đặc tả + bản sao canvas) và phiếu kế hoạch `2026-11-05-v9-ke-hoach.json`. Chưa sửa file nào trong `src/`.

## 05/11/2026 — Công cụ thiết kế cho Claude (không đổi app)
- Bác sĩ yêu cầu: bật skill frontend-design, viết design brief, và cho Claude tự chụp màn hình để sửa giao diện.
- Đã thêm: `CLAUDE.md` (Claude tự đọc khi mở dự án); `doi-agent/THIET_KE.md` (brief + bảng chấm 8 mục);
  skill `frontend-design` chính thức của Anthropic (giấy phép Apache 2.0) và skill `sua-giao-dien` (vòng chụp → nhìn → sửa) trong `.claude/skills/`;
  lệnh `npm run chup`; `.gitignore` chặn ảnh chụp và bản dựng. Agent Giao diện và bản đồ đã trỏ tới các file này.
- Mã app không đổi. Kiểm: npm test đạt; chụp thử 32 ảnh, ĐẠT.

## 29/10/2026 — v8.5 — Làm mượt đóng bảng
- Phiếu: `doi-agent/phieu-viec/2026-10-29-v8-5-lam-muot-dong-bang.json` (bác sĩ yêu cầu làm nốt 2 ghi chú của v8.4).
- Đã đổi (lời thường): bấm "Xoá việc" trong chi tiết việc thì bảng trượt xuống trước rồi việc mới biến mất; chạm vào danh sách khi bảng đang đóng thì không có gì xảy ra (không còn bị tính là lần chạm thứ nhất).
- Kết quả kiểm: kiểm thử độc lập ĐẠT; npm test 76/76; xoá đúng một lần; 12 tổ hợp đóng × thời điểm chạm đều không lọt xuống danh sách.

## 29/10/2026 — v8.4 — Chuyển động mượt, nút xoá chỉ biểu tượng
- Phiếu: `doi-agent/phieu-viec/2026-10-29-v8-4-chuyen-dong-nut-icon.json` (bác sĩ duyệt mô phỏng canvas bảng 10 và bảng 11).
- Đã đổi (lời thường):
  1. Vuốt trái để xoá bám theo ngón tay: nút thùng rác hiện dần từ phải sang trái, nhãn mờ dần; thả quá nửa thì mở, chưa tới thì trả về. Bấm xoá: dòng thu gọn mượt rồi mới biến mất.
  2. Nút xoá chỉ còn biểu tượng thùng rác, viền đỏ, không nền (sáng/tối); chạm nhanh ngay sau khi vuốt vẫn xoá được.
  3. Mọi bảng trượt lên: nền mờ dần rồi bảng trượt lên; đóng thì bảng trượt xuống rồi nền sáng lại. Máy tính: hộp hiện dần.
  4. Thiết bị bật "giảm chuyển động" thì tắt hiệu ứng.
- Kết quả kiểm: kiểm thử độc lập ĐẠT; npm test 76/76; đo từng bước kéo tăng đơn điệu, các dòng khác không vẽ lại khi kéo; chạm nút ở 100/300/600ms đều xoá đúng một lần; mọi bảng mở/đóng có chuyển động và gỡ sau khi đóng. Ghi chú: "Xoá việc" trong chi tiết việc đóng bảng ngay (không hoạt ảnh); trong lúc bảng đang đóng (~0,36 giây) cú chạm rơi xuống dòng phía sau. Chưa kiểm cảm giác ngón tay thật trên iPhone.

## 29/10/2026 — v8.3 — Sửa lỗi bảng dưới bị che trên iPhone
- Phiếu: `doi-agent/phieu-viec/2026-10-29-v8-3-sua-loi-bang-duoi.json` (bác sĩ gửi ảnh iPhone báo lỗi).
- Đã đổi (lời thường):
  1. Bảng chi tiết việc (và mọi bảng trượt lên khác) giờ luôn nằm trên cùng: không còn bị thanh "Thêm việc" che nút "Xoá việc", "Xong"; nền mờ phủ cả phần đầu trang.
  2. Tên việc dài hiện đủ (tối đa 3 dòng, dài hơn thì cuộn trong ô); Enter không xuống dòng.
- Kỹ thuật: `Sheet` (ui.jsx) dùng `createPortal(…, document.body)`; bảng điện thoại có class `sheet-ph`, CSS `.phone-app X` → `:is(.phone-app,.sheet-ph) X`; ô tên là textarea; luật 10 mới trong `tests/luat.test.js`.
- Nguyên nhân: trên Safari iPhone, bảng nằm trong vùng cuộn `.ph-main` bị kẹt lớp; Chromium giả lập không bị nên các lần kiểm trước không thấy.
- Kết quả kiểm: kiểm thử độc lập vòng 1 LỖI (bộ chụp dừng vì ô tên thành textarea; tên 68 ký tự mất dòng 3; cỡ chữ trong bảng to hơn 1px) → Điều phối sửa → vòng 2 ĐẠT; npm test 76/76; cỡ chữ trong 6 bảng giống v8.2 từng phần tử. Chưa kiểm trên Safari iPhone thật — nhờ bác sĩ xác nhận.

## 29/10/2026 — v8.2 — Nút xoá kiểu C, chi tiết việc
- Phiếu: `doi-agent/phieu-viec/2026-10-29-v8-2-xoa-c-chi-tiet-viec.json` (bác sĩ duyệt canvas "Ghi chú Sơ sinh v8 — thiết kế" bảng 8 và 9 ngày 29/10/2026).
- Đã đổi (lời thường):
  1. Nút xoá kiểu C: vuốt trái thì thẻ đứng yên, viền đỏ, nhãn cuối dòng đổi thành nút "Xoá" đỏ trong dòng (tab Việc, việc của bé ở Khám, thư viện viết tắt); PC rê chuột hiện nút "Xoá" viền đỏ cạnh nhãn.
  2. Chạm 2 lần vào việc mở bảng "chi tiết việc" cao ~50% màn hình (không tiêu đề): sửa tên, khu, nhãn, ghi chú rộng (lớn nhất), nút "Xoá việc" và "Xong"; tự lưu (tên rỗng không lưu).
  3. Bỏ chạm 3 lần, bảng nhãn riêng, bảng ghi chú cũ, vòng tròn nét đứt.
  4. Việc cũ: gắn nhãn mới trong bảng chi tiết thì chuyển sang kiểu mới (urgency vẫn giữ trong dữ liệu); không gắn thì giữ số cũ.
  5. Bảng dưới tự co trên bàn phím iPhone (visualViewport). Gợi ý trên tab Việc: "Chạm 2 lần: chi tiết · Vuốt trái: xoá".
  - Kỹ thuật: `ui.jsx` (SwipeRow kiểu C, Sheet cao ~50% + visualViewport); `Tasks.jsx` (TaskDetail đặt ở TaskGroups); `ThuVien.jsx`; `App.jsx`; `App.css`; `actions.js` (setTaskText, setTaskZone); `viec.js` (chuanTenViec, khuDeChon) + `tests/viec.test.js`.
- Kết quả kiểm: Kiểm thử độc lập ĐẠT; npm test 75/75; dựng thử thành công; bộ chụp tự động 0 lỗi; vùng chạm ≥44px, ô nhập ≥16px; thẻ không dịch khi vuốt, xoá = deleted ở 4 loại dòng sáng/tối; bảng 452px (53% màn hình); sửa tên/khu/nhãn/ghi chú/xoá đều đúng; việc cũ đúng; bàn phím giả lập đúng. Chưa kiểm được trên máy thật: bàn phím iPhone thật, vuốt cảm ứng thật.
- Quan sát: ghi vào Chờ duyệt mục 7 (mức Lưu ý); mục 1 cập nhật cho SwipeRow kiểu C và bàn phím iPhone.
- Ảnh chuẩn chưa cập nhật (xem Chờ duyệt mục 2).

## 29/10/2026 — v8.1 — Đợt 2: viết tắt
- Phiếu: `doi-agent/phieu-viec/2026-10-28-v8-dot2-viet-tat.json` (bác sĩ duyệt bản thiết kế v8 ngày 28/10/2026).
- Đã đổi (lời thường):
  1. Gõ "/chữ tắt" rồi dấu cách ở mọi ô gõ chữ (thêm việc, ghi chú việc, việc của bé, ghi chú của bé, khung Tổng hợp y lệnh) → tự thay bằng nội dung; không phân biệt hoa/thường; "8/10", "1/2", "x/kmdm" không đổi.
  2. Gõ "/km" hiện tối đa 4 gợi ý, chạm để chèn; sau khi thay có "Đã thay /key" và nút Hoàn tác khoảng 4 giây.
  3. Nút "/a" trên đầu mở "Thư viện viết tắt": thêm (trùng thì hỏi ghi đè), sửa bằng bút chì, tìm (gõ không dấu cũng ra), vuốt trái để xoá.
  4. 13 mục mẫu tự thêm một lần; mục đã xoá không quay lại. Thư viện được sao lưu cùng dữ liệu.
  - Kỹ thuật: bảng mới `abbrevs` qua `db.version(2)` (version(1) không đổi), có trong `DATA_TABLES`; `BACKUP_VERSION` giữ 1 (bảng tuỳ chọn: file cũ nhập được, app cũ nhập file mới được); file mới `src/lib/viet-tat.js`, `src/components/VietTat.jsx`, `src/components/ThuVien.jsx`; thẻ mới `doi-agent/the-tinh-nang/viet-tat.md`.
- Kết quả kiểm: Kiểm thử độc lập ĐẠT; npm test 73/73; dựng thử thành công (`npm run build` thật chạy trên GitHub Actions); vùng chạm ≥44px, ô nhập 16px, tiêu đề một dòng cả 2 tab; nâng cấp CSDL tại chỗ (bản đợt 1 → bản mới, cùng hồ sơ trình duyệt): dữ liệu cũ giống hệt từng byte, 13 mục mẫu, mở lại không nhân đôi, mục đã xoá không quay lại; sao lưu xuất/nhập qua giao diện đạt, nhập file kiểu cũ không lỗi; thay chữ đạt ở cả 5 loại ô; hồi quy đợt 1 và Khám đạt; tính tay 2 ca tuổi khớp.
- Quan sát: ghi vào Chờ duyệt mục 3–6 (mức Lưu ý).
- Ảnh chuẩn chưa cập nhật (xem Chờ duyệt mục 2).

## 28/10/2026 — v8.0 — Đợt 1: nhãn loại việc, khu mới, ghi chú, vuốt xoá
- Phiếu: `doi-agent/phieu-viec/2026-10-28-v8-dot1-viec.json` (bác sĩ duyệt bản thiết kế v8 ngày 28/10/2026).
- Đã đổi (lời thường):
  1. Tab Việc: 5 nhãn loại việc NV, BM, CK, HC, XN thay cho mức ưu tiên; chọn nhiều hoặc không chọn; sửa nhãn bằng chạm nhanh 3 lần vào cụm nhãn.
  2. Khu vực mới: NICU, CT, KAN, PS-PM, Ngoại Trú, DV, HP, HS. Khu cũ BM chỉ hiện khi còn việc cũ.
  3. Việc xếp: chưa xong trước, rồi theo thứ tự thêm (cả việc cũ). Luật nằm trong `src/lib/viec.js` có bài kiểm `tests/viec.test.js`.
  4. Chạm 2 lần vào dòng việc → ghi chú, hiện chữ nhỏ dưới tên việc.
  5. Bỏ dấu ×; vuốt trái → thùng rác (tab Việc và việc cần làm của bé trong Khám); PC rê chuột hiện thùng rác.
  6. Dữ liệu cũ giữ nguyên: việc cũ vẫn hiện số 1–4/NV (NV cũ màu tím, NV mới màu đỏ — đúng yêu cầu), chạm đổi vòng như trước.
  - Kỹ thuật: trường mới `tags`, `note` trên `tasks` là trường thường — không đổi CSDL hay định dạng sao lưu. Mục "byPri" trong Chờ duyệt đã xử lý xong (chuyển sang `sapViec`, có kiểm tra).
- Kết quả kiểm: Kiểm thử độc lập ĐẠT; npm test 55/55; dựng thử thành công; vùng chạm ≥44px, ô nhập ≥16px; kịch bản riêng 33/34 (dữ liệu cũ không đổi từng byte, chạm 1/2/3 lần đúng cả biên 1 giây, vuốt ngắn không mở, xoá = đánh dấu deleted); tương phản bản tối ≥4,5:1. Chưa kiểm được cuộn dọc bằng ngón tay thật; `npm run build` sẽ chạy trên GitHub Actions.
- Ảnh chuẩn chưa cập nhật, chờ bác sĩ xem trên máy thật.
- Việc tiếp theo: đợt 2 — viết tắt (phiếu `2026-10-28-v8-dot2-viet-tat.json` đã duyệt, chưa làm).

## 28/10/2026 — v7.2 — Sửa 4 mục chờ duyệt
- Phiếu: `doi-agent/phieu-viec/2026-10-28-sua-cho-duyet-1-4.json` (bác sĩ yêu cầu sửa mục 1–4 bảng "Chờ duyệt").
- Đã đổi (lời thường):
  1. "Lấy danh sách hôm qua" giờ giữ đúng thứ tự bé như hôm qua; bé thêm tay nằm cuối phòng. Thêm file `src/lib/thu-tu.js` và bài kiểm `tests/thu-tu.test.js` (7 bài). Bé của các ngày cũ vẫn xếp theo giờ tạo như trước; không đổi cơ sở dữ liệu hay định dạng sao lưu.
  2. Khung "Tổng hợp y lệnh" chữ 15px → 16px (Safari không còn tự phóng to khi chạm sửa).
  3. Xoá file minh hoạ cũ `src/components/TaskDemo.jsx`.
  4. Nút "Khám: còn x việc" cao 40px → 44px.
- Kết quả kiểm: Kiểm thử độc lập ĐẠT; npm test 47/47; dựng thử thành công; thứ tự bé đúng 6/6 lần chạy; lấy danh sách 2 lần không trùng; bảo mật đạt. `npm run build` chưa chạy được ở đây (mạng chặn npm) — sẽ chạy trên GitHub Actions.
- Trên GitHub cần xoá tay `src/components/TaskDemo.jsx` (tải lên không tự xoá file cũ).
- Ảnh chuẩn chưa cập nhật, chờ bác sĩ xem giao diện (nút cao hơn, chữ khung Tổng hợp lớn hơn).

## 28/10/2026 — v7.1 — Dựng đội agent và harness
- Phiếu: `doi-agent/phieu-viec/2026-10-28-dung-doi-agent.json` (bác sĩ đã duyệt kế hoạch).
- **App trên iPhone không đổi** (không file nào trong `src/` bị sửa).
- Thêm hồ sơ `doi-agent/`: bản đồ, 5 thẻ tính năng, 6 agent, quyết định đã chốt, bộ ca chuẩn lâm sàng (14 ca), mẫu phiếu việc, 9 ảnh chuẩn.
- Thêm harness:
  - `tests/luat.test.js` — 9 luật cứng kiểm bằng máy.
  - `tests/ban-do.test.js` — bản đồ khớp mã.
  - `tests/ca-chuan.test.js` — chạy bảng ca chuẩn lâm sàng.
  - `scripts/kiem-pham-vi.mjs` — chỉ sửa đúng file trong phiếu.
  - `scripts/dung-thu.mjs` — bản dựng thử khi không tải được npm.
  - `scripts/chup-giao-dien.mjs` — ảnh iPhone 15/PC sáng-tối, đo vùng chạm và ô nhập, thử "Lấy danh sách hôm qua", "Tính tuần tuổi", "Tổng hợp".
- `package.json`: lệnh `npm test` chạy thêm 3 file kiểm tra (không thêm thư viện).
- Kết quả kiểm: npm test 40/40 đạt; gài lỗi cố ý (15 kiểu, do Claude và agent Kiểm thử độc lập) → máy bắt được hết,
  trừ một kẽ hở ở luật 4 (câu import dùng nháy kép) — đã vá. Agent Kiểm thử độc lập báo ĐẠT; tự tính tay 6 ca chuẩn đều khớp.
- Bản dựng thật (`npm run build`) chưa chạy được trong môi trường Claude (mạng chặn npm) → sẽ chạy trên GitHub Actions.

## 11/12/2026: tab Rule

- Đã làm: tab Rule (danh sách, chi tiết, tra theo ngày, nhắc ở tab Việc), xem ảnh/PDF/Word/Excel trong app, gói sao lưu tệp riêng; `db.version(4)`. Thử trên Chromium và WebKit (393, 320, PC).
- Bác sĩ duyệt đưa lên app 11/12/2026. Chờ: thử trên iPhone thật; chưa lưu ảnh chuẩn.
