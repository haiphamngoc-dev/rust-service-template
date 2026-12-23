# Kiến trúc

Ứng dụng là modular monolith: một tiến trình, mỗi nghiệp vụ là một crate. Bên trong mỗi module là kiến trúc hexagonal (ports & adapters). Lý do chọn: [ADR 0001](adr/0001-architecture.md).

## Bên trong một module

```text
adapters/inbound ──> application ──> domain
                      │ ports
adapters/outbound ────┘
```

Mũi tên là chiều phụ thuộc, luôn hướng vào trong. `domain` không biết gì về bên ngoài. `application` chỉ biết `domain` và khai báo port; adapter ở ngoài phụ thuộc vào port đó.

| Bạn đang viết | Đặt ở | Ví dụ trong `greeting` |
|---|---|---|
| Entity, value object, quy tắc, lỗi nghiệp vụ | `domain/` | `domain/greeting.rs` |
| Các bước của một use case | `application/` | `application/greet.rs` |
| Interface để bên ngoài gọi vào | `application/ports/inbound.rs` | `Greet` |
| Interface cho thứ module cần | `application/ports/outbound.rs` | `SalutationSource` |
| Route, request, response, đổi lỗi sang HTTP | `adapters/inbound/http.rs` | |
| SQL, HTTP client, queue, file | `adapters/outbound/` | `fixed_salutation.rs` |
| Nối adapter với application | `lib.rs` | `routes()` |
| Middleware, định dạng lỗi chung | `crates/platform/` | |
| Biến môi trường | `crates/server/src/config.rs` | |

Unit test nằm cạnh code. Use case được test bằng một outbound port giả, xem `application/greet.rs`. Test cả ứng dụng nằm trong `crates/server/tests/`.

## Luật giữa các module

1. Module không phụ thuộc module khác; chỉ `server` biết tất cả. `cargo deny` trong CI sẽ báo lỗi nếu vi phạm.
2. Cần gì từ module khác thì khai báo outbound port; `server` cung cấp phần cài đặt.
3. Khi có database, mỗi module sở hữu schema riêng, không JOIN sang schema khác.
4. `platform` không chứa nghiệp vụ.

Nhờ vậy, khi cần scale riêng, một module có thể chuyển thành service bằng cách thay adapter mà không sửa `domain` và `application`.
