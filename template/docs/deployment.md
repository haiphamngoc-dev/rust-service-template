# Triển khai

Repo chỉ cung cấp `Dockerfile`.

- **Port 8080:** API và health check
- **Port 9090:** `GET /metrics`, không có xác thực. **Không khai báo port này trong Service public**; dùng NetworkPolicy để chỉ Prometheus gọi được vào
- **Liveness:** `GET /health/live`. **Readiness:** `GET /health/ready`
- **User:** 65532, không phải root; không cần ghi đĩa
- **`terminationGracePeriodSeconds`:** lớn hơn `SHUTDOWN_DELAY_SECS` + `REQUEST_TIMEOUT_SECS`; mặc định 30 là đủ. Kết nối chưa xong sau khoảng đó sẽ bị đóng

**Ứng dụng chưa có xác thực.** Hãy thêm trước khi đưa API thật ra ngoài.

| Biến | Mặc định | Ý nghĩa |
|---|---|---|
| `LISTEN_ADDR` | `127.0.0.1:8080` | Trong Docker là `0.0.0.0:8080` |
| `METRICS_ADDR` | `127.0.0.1:9090` | Port riêng cho `/metrics`; trong Docker là `0.0.0.0:9090` |
| `REQUEST_TIMEOUT_SECS` | `10` | Quá hạn trả về 503 |
| `SHUTDOWN_DELAY_SECS` | `0` | Vẫn nhận request thêm bao lâu sau SIGTERM; trong Docker là `5` |
| `RUST_LOG` | `info` | Mức log; `http=warn` để chỉ ghi các request lỗi 5xx, ví dụ `info,http=warn`. Sai cú pháp thì ứng dụng không khởi động |
| `TZ` | UTC | Múi giờ của log, ví dụ `Asia/Ho_Chi_Minh`. Tên không tồn tại thì ứng dụng không khởi động |
| `RUST_BACKTRACE` | trống | Đặt `1` để ghi thêm backtrace khi có panic |
| `NO_COLOR` | trống | Đặt giá trị bất kỳ để tắt màu của log |

## Định dạng log

Log ghi ra stdout, cùng một định dạng ở mọi môi trường:

```text
2026-01-31T09:05:07.123Z  INFO 4242 --- [           main] [] server                                   : listening addr=127.0.0.1:8080
thời gian                 mức  PID      [thread]          [requestId] logger                          : nội dung
```

Thời gian theo ISO 8601, luôn kèm múi giờ: `Z` là UTC, hoặc độ lệch như `+07:00` khi đặt `TZ`. Màu chỉ bật khi chạy trong terminal, nên log thu thập từ K8s không lẫn mã màu. Sửa bố cục tại `crates/platform/src/telemetry/console.rs`.

Mỗi request có một dòng với logger `http`, gồm method, đường dẫn, mã trả về và thời gian:

```text
2026-01-31T09:05:07.123Z  INFO 4242 --- [tokio-rt-worker] [req-42] http                                     : GET /v1/greeting 200 1ms
```

- Lỗi 5xx ghi ở mức `WARN`. Lỗi nội bộ còn có thêm một dòng `ERROR` ghi nguyên nhân, cùng `requestId`.
- Health check thành công không được ghi. Query string không bao giờ được ghi vì có thể chứa dữ liệu cá nhân.
- `requestId` lấy từ header `x-request-id` và được trả lại cho bên gọi; nếu không có, dài quá 128 ký tự, hoặc chứa khoảng trắng hay `[` `]` thì ứng dụng tự sinh.
- Panic ghi một dòng `ERROR` với logger `panic`, gồm nguyên nhân và vị trí trong code.

## Metrics

| Metric | Ý nghĩa |
|---|---|
| `http_request_duration_seconds` | Histogram thời gian xử lý, nhãn `method`, `route`, `status` |
| `process_*` | CPU, RAM, số file đang mở, thời điểm khởi động (chỉ có trên Linux) |

`route` là mẫu đường dẫn, ví dụ `/v1/users/{id}`; đường dẫn không tồn tại được gộp thành `unknown`. Truy vấn thường dùng:

```promql
# Số request mỗi giây
sum(rate(http_request_duration_seconds_count[5m])) by (route)
# Tỉ lệ lỗi 5xx
sum(rate(http_request_duration_seconds_count{status=~"5.."}[5m])) / sum(rate(http_request_duration_seconds_count[5m]))
# p99
histogram_quantile(0.99, sum(rate(http_request_duration_seconds_bucket[5m])) by (le, route))
```

Cách thêm metric riêng: xem đầu file `crates/platform/src/metrics.rs`.
