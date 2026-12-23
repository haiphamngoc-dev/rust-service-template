# {{project-name}}

{{description}}

## Chạy local

Cần có Rust (qua rustup), [`just`](https://just.systems) và `cargo-deny`: `cargo install --locked just cargo-deny`.

```sh
cp .env.example .env
just run
```

```sh
curl localhost:8080/health/live              # {"status":"ok"}
curl localhost:9090/metrics                  # metrics cho Prometheus
curl localhost:8080/v1/greeting              # {"message":"Hello, World!"}
curl 'localhost:8080/v1/greeting?name=Lan'   # {"message":"Hello, Lan!"}
```

Hãy commit `Cargo.lock`; CI và Docker cần file này.

## Cấu trúc

```text
crates/
├── server/      # điểm chạy: cấu hình, ghép các module
├── greeting/    # module mẫu "hello world"
└── platform/    # kỹ thuật dùng chung: lỗi, middleware, health check, metrics, log
```

Mỗi module theo kiến trúc hexagonal:

```text
src/
├── domain/            # quy tắc nghiệp vụ
├── application/       # use case
│   └── ports/         # interface: inbound (được gọi), outbound (cần gọi)
└── adapters/
    ├── inbound/       # HTTP, consumer
    └── outbound/      # database, hệ thống ngoài
```

Chi tiết đặt code ở đâu: [docs/architecture.md](docs/architecture.md).

### Xoá module mẫu

Khi đã có module của mình: xoá thư mục `crates/greeting`, file `crates/server/tests/greeting.rs`, và các dòng có `greeting` trong `Cargo.toml`, `crates/server/Cargo.toml`, `crates/server/src/lib.rs`, `deny.toml`.

## Các lệnh

| Lệnh | Tác dụng |
|---|---|
| `just run` | Chạy ứng dụng |
| `just test` | Chạy test |
| `just check` | Format, clippy, kiểm tra dependency |
| `just new-module <tên>` | Tạo module mới đúng cấu trúc và nối vào ứng dụng |
| `just release <phiên bản>` | Chuẩn bị phát hành |

## Tài liệu

- [Kiến trúc](docs/architecture.md) · [Triển khai](docs/deployment.md) · [ADR](docs/adr/)
- [Đóng góp](CONTRIBUTING.md) · [Bảo mật](SECURITY.md) · [Lịch sử thay đổi](CHANGELOG.md)
