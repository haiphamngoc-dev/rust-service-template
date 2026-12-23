# Đóng góp

## Quy trình

1. Tạo nhánh từ `main`.
2. Viết code đúng vị trí theo [docs/architecture.md](docs/architecture.md), kèm test.
3. Chạy `just check` và `just test`.
4. Ghi thay đổi vào `CHANGELOG.md`.
5. Mở PR/MR và điền đủ mẫu.

## Quy ước code

- Không dùng `unwrap()` hay `expect()` ngoài test; CI sẽ chặn. Trả về `AppError` thay cho panic.
- Không ghi mật khẩu, token hay dữ liệu cá nhân vào log.
- Quyết định kiến trúc quan trọng cần một ADR trong `docs/adr/`.

## CHANGELOG

Theo [Keep a Changelog 1.1.0](https://keepachangelog.com/en/1.1.0/). Thêm vào mục `[Unreleased]`, dưới đúng nhóm:

| Nhóm | Dùng khi |
| --- | --- |
| `Added` | Tính năng mới |
| `Changed` | Thay đổi tính năng đang có |
| `Deprecated` | Tính năng sắp bị gỡ |
| `Removed` | Tính năng đã gỡ |
| `Fixed` | Sửa lỗi |
| `Security` | Sửa lỗ hổng |

Chỉ tạo nhóm khi có nội dung. Viết cho người dùng hệ thống, không chép commit message.

## Nâng phiên bản Rust

Sửa cùng lúc: `rust-toolchain.toml`, `rust-version` trong `Cargo.toml`, image trong `Dockerfile` và trong `.gitlab-ci.yml` (nếu có).

## Phát hành

Đánh số theo [Semantic Versioning](https://semver.org/).

```sh
just release 1.2.0
```

Lệnh này chuyển `[Unreleased]` thành phiên bản mới kèm ngày, cập nhật link so sánh và số phiên bản trong `Cargo.toml`. Xem lại rồi commit và gắn tag theo hướng dẫn được in ra.
