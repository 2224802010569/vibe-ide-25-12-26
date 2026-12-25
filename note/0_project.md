# PROJECT.md

## Goal
IDE cho newbie vibe code: ép quy chuẩn tối thiểu theo UC, giảm tốn token và thời gian.
Code được.

## MVP
- UC flow: mô tả (bắt buộc); test case, phạm vi file (agent sinh/bổ sung)
  → user duyệt → code → test case
    + pass → user xem diff → accept/reject
    + fail -> code lại
- Agent qua API key, agent web
- Các agent có thể giao tiếp với nhau để hoàn thành task

## Out of scope
Marketplace riêng, cộng tác realtime, cloud sync, deploy, tự train model

## Done
Newbie tạo 1 Module/UC → code → test pass → accept, không cần rời IDE

## Tech
- UI: Rust + GPUI
- Backend: Rust
- Editor, terminal, LSP: ưu tiên dùng thư viện có sẵn
- Lưu trữ: SQLite

## Architecture
- Module ngang cấp, kể cả main; mỗi module là 1 crate, gồm ui / service
- main: mở app, khởi tạo module, chạy event bus
- Module <-> module: chỉ qua event bus
- UI <-> service: ui gửi command, service trả event
- contracts: kiểu chung cho command và event; module chỉ phụ thuộc crate này
- Event: `module.action` + {id, ucId, source, payload}