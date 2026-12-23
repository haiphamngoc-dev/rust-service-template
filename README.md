# Rust service template

Template nội bộ để bắt đầu một backend Rust với cấu trúc thư mục theo kiến trúc hexagonal. Có sẵn health check và một API hello world; nghiệp vụ do bạn tự viết.

## Tạo service mới

```sh
cargo install cargo-generate   # chỉ cần một lần
cargo generate --git <URL-của-repo-này> --name my-service
cd my-service
```

Khi được hỏi, chọn `github` hoặc `gitlab` để có đúng file CI. Repo private thì dùng URL SSH.

Làm tiếp theo README trong service vừa tạo.

## Có gì sẵn

- **Cấu trúc** `domain`, `application` (ports), `adapters` cho mỗi module; `just new-module <tên>` tạo module mới
- **API:** `/health/live`, `/health/ready`, `/v1/greeting`; `/metrics` ở port riêng
- **Nền:** Axum, cấu hình qua biến môi trường, log dạng text một dòng cho mỗi request, metrics Prometheus, request ID, timeout, graceful shutdown, lỗi theo RFC 9457
- **File dự án:** `CHANGELOG.md` theo Keep a Changelog 1.1.0, `CONTRIBUTING.md`, `SECURITY.md`, `CODEOWNERS`, mẫu PR/MR, `docs/` và ADR
- **CI** cho GitHub Actions hoặc GitLab CI, và `Dockerfile`

Database, xác thực, distributed tracing không có sẵn; thêm khi dự án cần.

## Sửa template

- `template/` là nội dung được sinh ra; phần còn lại chỉ phục vụ repo này.
- `{{project-name}}`, `{{description}}` và `{{repository}}` được thay khi sinh. File CI được chép nguyên văn.
- Kiểm tra bằng cách sinh thử:

  ```sh
  cargo generate --path . --name demo-service --destination /tmp
  ```

- `template/templates/module/` là khung của module mới; `scripts/new-module.sh` chép và nối nó vào ứng dụng.
- CI sinh một service, thêm một module, rồi chạy lint và test. Trên GitHub, CI còn build image và chạy hằng tuần; trên GitLab, hãy tự tạo pipeline schedule.
- Ghi mọi thay đổi của template vào `CHANGELOG.md`.
- Thay đổi template **không** tự cập nhật các service đã tạo. Hãy gắn tag phiên bản (`cargo generate --tag v1.0.0 ...`) và ghi lại thay đổi để các team tự áp dụng.
