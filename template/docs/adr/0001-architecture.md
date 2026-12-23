# 0001. Modular monolith với kiến trúc hexagonal

- **Trạng thái:** Chấp nhận

## Bối cảnh

Lúc đầu chưa biết rõ ranh giới nghiệp vụ và mức tải. Microservices ngay từ đầu làm tăng chi phí vận hành; monolith không có ranh giới thì về sau khó tách.

## Quyết định

Một ứng dụng, mỗi nghiệp vụ là một crate. Trong mỗi crate, nghiệp vụ tách khỏi công nghệ bằng port và adapter. CI kiểm tra để các module không phụ thuộc trực tiếp vào nhau.

## Hệ quả

- Test nghiệp vụ không cần database hay mạng.
- Đổi công nghệ hoặc tách service chỉ phải thay adapter.
- Nhiều file hơn so với viết gộp, kể cả với tính năng nhỏ.
