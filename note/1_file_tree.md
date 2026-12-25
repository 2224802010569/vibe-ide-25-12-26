# FILE_TREE.md

Nguyên tắc: **crate = đối tượng, folder = UC, mỗi UC chứa cả ui và service.**

## 1. Toàn cục

```text
ide/
├── Cargo.toml                 # workspace
├── PROJECT.md
├── FILE_TREE.md
└── crates/
    ├── main/                  # mở app, layout, chạy event bus, khởi tạo module
    ├── contracts/             # kiểu dùng chung giữa các crate
    │
    ├── project/               # Dự án
    │   └── src/{open, file_tree}/
    ├── uc/                    # Use Case của người dùng, giữ luồng chính
    │   └── src/{create, draft, approve, progress}/
    ├── agent/                 # Agent
    │   └── src/{connect, chat, draft_spec, write_code, collaborate}/
    ├── change/                # Thay đổi code
    │   └── src/{stage, review_diff, accept, reject}/
    ├── testrun/               # Lần chạy test
    │   └── src/{run, show_result}/
    ├── editor/
    │   └── src/{edit_file, lsp}/
    └── terminal/
        └── src/{session}/
```

## 2. contracts

```text
crates/contracts/
├── Cargo.toml
└── src/
    ├── lib.rs
    ├── envelope.rs            # {id, ucId, source, payload}
    ├── bus.rs                 # trait Bus: publish, subscribe
    ├── agent/
    │   ├── mod.rs
    │   ├── chat.rs
    │   ├── draft_spec.rs
    │   └── write_code.rs
    └── <crate khác>/          # project, uc, change, testrun...
        └── <uc>.rs            # chỉ tạo khi crate khác cần dùng
```

## 3. Một crate (ví dụ `agent`)

```text
crates/agent/
├── Cargo.toml                 # nội bộ chỉ phụ thuộc contracts
├── README.md                  # Agent làm gì, có UC nào, nhận/phát event nào
├── migrations/                # bảng SQLite của Agent
└── src/
    ├── lib.rs                 # đăng ký các UC vào bus
    ├── domain/                # Agent là gì
    │   ├── mod.rs
    │   ├── agent.rs           # vai trò, trạng thái
    │   ├── session.rs         # lịch sử hội thoại
    │   └── context.rs         # chọn ngữ cảnh, giới hạn token
    ├── infra/                 # giao tiếp với bên ngoài
    │   ├── mod.rs
    │   ├── provider.rs        # trait Provider
    │   ├── api_key.rs
    │   ├── web.rs
    │   └── store.rs           # SQLite
    ├── internal/              # giao tiếp giữa các UC trong crate
    │   ├── mod.rs
    │   ├── contract.rs        # kiểu pub(crate)
    │   └── events.rs          # tên event nội bộ
    ├── connect/
    ├── chat/
    ├── draft_spec/
    ├── write_code/
    └── collaborate/
```

## 4. Một UC (ví dụ `chat`)

```text
crates/agent/src/chat/
├── mod.rs                     # register(): nối UC vào bus
├── README.md                  # luồng, tiêu chí đúng,...
├── contract.rs                # command/event giữa ui và service
├── events.rs                  # UC nghe gì, phát gì (chỉ nối dây)
├── ui.rs                      # GPUI: gửi command, nghe event
├── service.rs                 # xử lý command, phát event, không import GPUI
└── tests.rs                   # test với bus và provider giả
```

Các UC khác dùng cùng khuôn. File nào chưa có nội dung thì chưa tạo.

## 5. Giao tiếp

| Cấp | Ai cần biết | Đặt ở | Ví dụ |
|---|---|---|---|
| 1 | ui và service của một UC | `<uc>/contract.rs` | `SendMessage`, `TokenReceived` |
| 2 | Các UC trong cùng crate | `internal/contract.rs` | `SpecRequested` |
| 3 | Các crate khác nhau | `contracts/<crate>/<uc>.rs` | `SpecDrafted`, `CodeWritten` |

```text
chat/ui ──SendMessage──▶ chat/service
chat/service ──SpecRequested──▶ draft_spec/service   (cấp 2)
draft_spec/service ──SpecDrafted──▶ uc/approve       (cấp 3)
```

Tên event theo dạng `module.action`.

## 6. Quy tắc

1. UC không import code của UC khác. Dùng chung qua `domain/`, `infra/`, `internal/`.
2. Crate này không phụ thuộc crate kia, chỉ phụ thuộc `contracts`. Riêng `main` phụ thuộc các module để khởi tạo.
3. Code chỉ đưa lên `domain/` khi có từ 2 UC dùng.
4. Kiểu dữ liệu đặt ở cấp thấp nhất, chỉ nâng lên khi cần.
5. Chỉ dùng một event bus cho cả cấp 1, 2, 3.
6. `uc/progress` là nơi duy nhất giữ state machine: duyệt → code → test → fail thì code lại (có giới hạn số lần) → xem diff → accept/reject.
7. Agent chỉ ghi vào vùng tạm `change/stage`, đúng phạm vi file đã duyệt. Accept mới ghi vào dự án.
8. `ucId` là Use Case của người dùng, không phải folder UC trong code.