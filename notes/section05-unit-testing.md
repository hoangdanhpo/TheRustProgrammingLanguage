# Section 5: Unit testing

> Slide: `rust-part-1-...pdf`, trang 99–107.

| # | Bài | Ghi chú | Code |
|---|---|---|---|
| 23 | Unit testing | [Bài 23](#bài-23-unit-testing) | [s05_23_unit_testing](../projects/s05_23_unit_testing/src/main.rs) · bài tập [s05_23_tdd_battery](../exercises/s05_23_tdd_battery/src/main.rs) |
| 24 | Writing test cases | [Bài 24](#bài-24-writing-test-cases) | [s05_24_writing_test_cases](../projects/s05_24_writing_test_cases/src/main.rs) |
| 25 | Standard library assert macros | [Bài 25](#bài-25-standard-library-assert-macros) | [s05_25_assert_macros](../projects/s05_25_assert_macros/src/main.rs) |
| 26 | Writing test cases contd. | [Bài 26](#bài-26-writing-test-cases-contd) | [s05_26_writing_test_cases_contd](../projects/s05_26_writing_test_cases_contd/src/main.rs) |

➡️ [Tổng kết Section 5](#-tổng-kết-section-5-unit-testing)

---

## Bài 23: Unit testing

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Biết Rust có **sẵn framework test** trong ngôn ngữ, chạy bằng một lệnh `cargo test`
- Phân biệt **unit test**, **integration test**, **doc test**
- Hiểu quy trình **TDD** (Red → Green → Refactor) và so sánh với **TLD**
- Tự viết và chạy được unit test đầu tiên cho một hàm embedded

### 1. Rust có sẵn framework test
- Framework test là **một phần của Rust và thư viện chuẩn**: không cần cài thêm thư viện hay package nào.
- **Tích hợp với Cargo**: viết test xong, gõ **`cargo test`**. Cargo tự compile, chạy toàn bộ test, gom kết quả và in báo cáo.

```
cargo test
   │
   ├─► compile code + các hàm có #[test]   (bản build riêng cho test)
   ├─► chạy từng test  (mặc định song song, nhiều thread)
   └─► báo cáo:  test tests::adc_max_is_3300_mv ... ok
                 test result: ok. 4 passed; 0 failed
```

🆚 **So với C/C++:**

| | C/C++ | Rust |
|---|---|---|
| Framework test | **Không có sẵn**, phải chọn và cài: Unity, CppUTest, GoogleTest, Ceedling... | **Có sẵn** |
| Cấu hình build cho test | Tự viết Makefile/CMake: target riêng, link framework | Không cần, Cargo lo hết |
| Chạy test | `make test`, `ctest`... tùy dự án | Luôn là `cargo test` |
| Test nằm ở đâu | File riêng (`test_uart.c`) | Ngay **cùng file** với code (unit test) hoặc thư mục `tests/` (integration test) |

> 💡 **Embedded:** trong C, muốn unit test driver thường phải dựng cả hệ thống (Ceedling + Unity + CMock) để chạy test trên PC. Với Rust, phần **logic thuần** (tính toán, parse giao thức, state machine, CRC...) viết vào hàm riêng rồi `cargo test` ngay trên PC, không cần board.

### 2. Các loại test trong Rust
| Loại | Test cái gì | Ở đâu |
|---|---|---|
| **Unit test** | **Từng** hàm/method/module **riêng lẻ**: so sánh giá trị **mong đợi** (expected) với giá trị **thực tế** (actual) hàm trả về | Cùng file với code, trong `mod tests` |
| **Integration test** | **Nhiều thành phần ghép lại** có chạy đúng cùng nhau không | Thư mục `tests/` |
| **Doc test** | Code ví dụ trong **doc comment** (`///`) có đúng và chạy được không | Trong comment `///` |
| Benchmark, load test... | Hiệu năng, chịu tải | Dùng thư viện ngoài |

```
       ┌───────────── Integration test ─────────────┐
       │   uart_driver  +  protocol_parser  +  app   │
       └────────────────────────────────────────────┘
          ▲                 ▲                ▲
     ┌─────────┐      ┌───────────┐     ┌────────┐
     │unit test│      │ unit test │     │unit test│   ← mỗi phần test RIÊNG
     └─────────┘      └───────────┘     └────────┘
```

**Không có sẵn:** **mocking** (giả lập các thành phần phụ thuộc phức tạp để test một phần riêng lẻ). Muốn mock thì dùng crate bên ngoài, khai báo trong `[dependencies]` (vd `mockall`).

> 💡 **Embedded:** mock rất quan trọng khi test driver: giả lập thanh ghi hoặc bus I2C để test driver cảm biến mà không cần phần cứng. Trong C thì dùng CMock / fff.

### 3. Unit test đầu tiên (xem trước, chi tiết ở bài sau)
```rust
fn adc_to_millivolts(raw: u16) -> u32 { ... }   // code thật

#[cfg(test)]            // chỉ compile module này khi chạy `cargo test`
mod tests {             // module chứa test
    use super::*;       // lấy các hàm của file này vào để dùng

    #[test]             // đánh dấu: đây là một test case
    fn adc_max_is_3300_mv() {
        assert_eq!(adc_to_millivolts(4095), 3300);   // actual == expected ?
    }
}
```
- `#[cfg(test)]` ≈ `#ifdef UNIT_TEST` trong C: code test **không có** trong binary thật (firmware không bị phình).
- `assert_eq!(a, b)`: nếu `a != b` thì **panic**, test bị đánh dấu **FAILED**, và in ra cả 2 giá trị.

### 4. TDD: Test-Driven Development
**Test dẫn dắt việc viết code**: viết **test trước**, code sau.

```
              ┌──────────────────────────┐
              │ 1. 🔴 RED                 │
              │ Viết một test sẽ FAIL     │
              └────────────┬─────────────┘
                           ▼
┌──────────────────────────┐    ┌──────────────────────────┐
│ 3. 🔵 REFACTOR            │    │ 2. 🟢 GREEN               │
│ Làm sạch code             │◄───│ Viết code VỪA ĐỦ để pass  │
│ (bỏ trùng lặp, đặt tên)   │    │                          │
└──────────────────────────┘    └──────────────────────────┘
        └──────── lặp lại với test tiếp theo ────────►
```

**Quy trình chi tiết** (theo slide trang 103):
```
 Tính năng mới
      │
      ▼
 ① Chọn bước NHỎ NHẤT (hàm rỗng, 1 biến...) ─► viết TEST cho nó trước (chưa viết code)
      │
      ▼
 ② Compile ──FAIL──► thêm code VỪA ĐỦ để compile được ──┐
      │                                                 │
      ▼ PASS (compile được)  ◄───────────────────────────┘
 ③ Chạy test ──FAIL──► sửa code VỪA ĐỦ để test pass ──► chạy lại ③
      │
      ▼ PASS
 ④ Refactor (đặt tên rõ, bỏ trùng lặp...) ─► chạy lại TOÀN BỘ test (không được làm hỏng test cũ)
      │
      ▼
 Lặp lại với test case / bước nhỏ tiếp theo
```

#### 🔬 Thực hành TDD: hàm đổi ADC 12-bit → millivolt
**Yêu cầu:** ADC 12-bit (0..4095), Vref = 3300 mV. Viết `adc_to_millivolts(raw: u16) -> u32`.

**Vòng 1, bước ① RED:** chỉ viết test, **chưa có hàm**:
```rust
#[test]
fn adc_max_is_3300_mv() {
    assert_eq!(adc_to_millivolts(4095), 3300);
}
```
`cargo test` → **compile lỗi** (đúng như TDD mong đợi):
```
error[E0425]: cannot find function `adc_to_millivolts` in this scope
error: could not compile `adc_tdd` (bin "adc_tdd" test) due to 1 previous error; 1 warning emitted
```

**Bước ②: code vừa đủ để compile:**
```rust
fn adc_to_millivolts(raw: u16) -> u32 {
    let _ = raw;
    0
}
```
`cargo test` → compile được, nhưng **test FAIL**:
```
running 1 test
tests::adc_max_is_3300_mv --- FAILED
failures:
---- tests::adc_max_is_3300_mv stdout ----
thread 'tests::adc_max_is_3300_mv' (2688) panicked at src\main.rs:14:9:
assertion `left == right` failed
  left: 0
 right: 3300
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
failures:
    tests::adc_max_is_3300_mv
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
error: test failed, to rerun pass `--bin adc_tdd`
```
`left` là giá trị thực tế (0), `right` là giá trị mong đợi (3300).

**Bước ③ GREEN:** sửa vừa đủ để pass → công thức `raw * 3300 / 4095`.

**Bước ④ REFACTOR:** thay số "magic" bằng hằng số có tên `VREF_MV`, `ADC_MAX`.

**Các vòng tiếp theo:** mỗi vòng thêm **một** test → RED → GREEN → REFACTOR:
| Vòng | Test mới | Khiến code thay đổi gì |
|---|---|---|
| 1 | `4095 → 3300` | Có công thức |
| 2 | `0 → 0` | (pass luôn) |
| 3 | `2048 → 1650` | Kiểm tra làm tròn: phải **nhân trước, chia sau** (chia trước thì `2048 / 4095 = 0`!) |
| 4 | `5000 → 3300` (nhiễu, giá trị vượt 12-bit) | Thêm `.min(ADC_MAX)` để kẹp giá trị |

> 💡 Vòng 4 là ví dụ điển hình: **nghĩ ra test trước** buộc bạn nghĩ tới trường hợp đầu vào sai, điều thường bị quên khi viết code trước.

### 5. Lợi ích của TDD
| Lợi ích | Nghĩa là |
|---|---|
| **Phát triển từng bước nhỏ** | Chia phần mềm thành các mẩu nhỏ, test được → dễ quản lý độ phức tạp |
| **Phản hồi liên tục** | Chạy test thường xuyên → biết ngay chỗ nào hỏng, phát hiện lỗi sớm |
| **Tiết kiệm thời gian** | Ít phải test bằng tay (nạp firmware, bấm nút, nhìn log...) |
| **Refactor tự tin** | Có test làm "lưới an toàn": sửa code xong chạy lại test, hỏng là biết ngay |
| **Chất lượng tốt hơn** | Bắt lỗi sớm trong quá trình phát triển |
| **Thiết kế tốt hơn** | Nghĩ về test trước → code tách thành hàm nhỏ, rõ ràng, dễ test |
| **Bảo trì dễ hơn** | Test cũ giúp hiểu code và sửa mà không vô tình làm hỏng chỗ khác |

### 6. TLD: Test-Last Development
- **Viết code trước**, xong tính năng rồi mới viết test.
- Gần với cách làm truyền thống: test là **một giai đoạn riêng** sau khi code xong.

| | TDD | TLD |
|---|---|---|
| Thứ tự | Test → Code → Refactor | Code → Test |
| Ưu điểm | Thiết kế tốt, bao phủ test cao, refactor an toàn | Nhanh lúc đầu, quen thuộc |
| Nhược điểm | Chậm lúc đầu, cần kỷ luật | Dễ bỏ sót test ("hết thời gian rồi") · code khó test vì không thiết kế để test |

**Cái nào tốt hơn?** (slide trang 107): tranh luận **vẫn chưa ngã ngũ**. Nhiều công ty làm **kết hợp**:
- **TDD** cho phần **quan trọng**, nơi bug gây hậu quả nặng
- **TLD** cho phần ít quan trọng, nơi **tốc độ phát triển** quan trọng hơn

> 💡 **Embedded:** phần nên TDD là **logic có thể tính sai**: chuyển đổi ADC/cảm biến, parse giao thức (UART frame, Modbus, BLE packet), CRC/checksum, state machine, điều khiển PID, kiểm tra giới hạn an toàn (quá dòng, quá nhiệt). Phần ít cần là code "dán" thanh ghi, khởi tạo ngoại vi (vốn phải test trên board).

### 7. ⚠️ Nâng cao: viết code embedded sao cho test được (bổ sung)
Ý tưởng cốt lõi: **tách logic ra khỏi phần cứng**.
```
 ┌────────────────────────┐        ┌──────────────────────────┐
 │  Phần cứng (khó test)   │        │  Logic thuần (dễ test)    │
 │  đọc thanh ghi ADC      │──raw──►│  adc_to_millivolts(raw)   │◄── cargo test trên PC
 │  ghi GPIO, UART...      │◄─kq────│  battery_percent(mv)      │
 └────────────────────────┘        └──────────────────────────┘
```
- Hàm logic **nhận số và trả số**, không tự đọc thanh ghi → test được trên PC.
- Phần đọc/ghi phần cứng giữ **thật mỏng**.
- Đây cũng là thiết kế tốt trong C. Rust làm việc test dễ đến mức bạn **sẽ thật sự viết test**.

### 8. 💻 Code đầy đủ
📄 [projects/s05_23_unit_testing/src/main.rs](../projects/s05_23_unit_testing/src/main.rs)

```rust
//! Section 5 - Bài 23: Unit testing — giới thiệu & TDD
//!
//! Ví dụ TDD: đổi giá trị ADC 12-bit (0..=4095) sang millivolt (Vref = 3300 mV)
//!
//! Chạy chương trình: cargo run  -q -p s05_23_unit_testing
//! Chạy test:         cargo test -q -p s05_23_unit_testing
//!                    cargo test -p s05_23_unit_testing      (xem tên từng test)

/// Điện áp tham chiếu của ADC (mV)
const VREF_MV: u32 = 3300;
/// Giá trị lớn nhất của ADC 12-bit = 2^12 - 1
const ADC_MAX: u32 = (1 << 12) - 1; // 4095

/// Đổi giá trị ADC thô sang millivolt: mV = raw * VREF / ADC_MAX
fn adc_to_millivolts(raw: u16) -> u32 {
    let raw = u32::from(raw).min(ADC_MAX); // > 4095 (nhiễu/sai) → kẹp lại
    raw * VREF_MV / ADC_MAX // nhân TRƯỚC rồi mới chia để không mất độ chính xác
}

fn main() {
    for raw in [0, 1024, 2048, 4095] {
        println!("ADC {raw:4} → {:4} mV", adc_to_millivolts(raw));
    }
}

// ── Test: chỉ được compile khi chạy `cargo test` ────────────────────
#[cfg(test)]
mod tests {
    use super::*; // lấy các hàm của module cha (file này) vào để test

    // Vòng TDD 1
    #[test]
    fn adc_max_is_3300_mv() {
        assert_eq!(adc_to_millivolts(4095), 3300);
    }

    // Vòng TDD 2
    #[test]
    fn adc_zero_is_0_mv() {
        assert_eq!(adc_to_millivolts(0), 0);
    }

    // Vòng TDD 3
    #[test]
    fn adc_half_is_about_1650_mv() {
        assert_eq!(adc_to_millivolts(2048), 1650);
    }

    // Vòng TDD 4: input lỗi lớn hơn 4095 không được vượt Vref
    #[test]
    fn adc_over_range_is_clamped() {
        assert_eq!(adc_to_millivolts(5000), 3300);
        assert_eq!(adc_to_millivolts(u16::MAX), 3300);
    }
}
```

**Output** `cargo run -q -p s05_23_unit_testing`:
```
ADC    0 →    0 mV
ADC 1024 →  825 mV
ADC 2048 → 1650 mV
ADC 4095 → 3300 mV
```

**Output** `cargo test -p s05_23_unit_testing`:
```
running 4 tests
test tests::adc_half_is_about_1650_mv ... ok
test tests::adc_zero_is_0_mv ... ok
test tests::adc_over_range_is_clamped ... ok
test tests::adc_max_is_3300_mv ... ok
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```
> 📝 Thứ tự các dòng `test ... ok` có thể **khác** giữa các lần chạy, vì các test chạy **song song** trên nhiều thread.

### 🏋️ Bài tập

**Bài 1 (cơ bản): Đọc hiểu kết quả test.** Trong file code ở trên, đổi test `adc_zero_is_0_mv` thành `assert_eq!(adc_to_millivolts(0), 1);` rồi chạy `cargo test -p s05_23_unit_testing`.
- Câu hỏi: có mấy test pass, mấy test fail? `left` và `right` là gì?
- **Lời giải:** `3 passed; 1 failed`. Test fail in ra `left: 0` (thực tế) và `right: 1` (mong đợi). Các test khác **vẫn chạy** vì mỗi test độc lập, một test panic không làm dừng test khác. Nhớ sửa lại cho đúng.

**Bài 2 (embedded): TDD hàm tính % pin Li-ion.** Viết `battery_percent(mv: u32) -> u8`:
- 3000 mV (cạn) → 0 %, 4200 mV (đầy) → 100 %, ở giữa tuyến tính (3600 mV → 50 %)
- Dưới 3000 → 0 %, trên 4200 → 100 %

Làm theo TDD: viết **từng test một**, chạy cho fail rồi mới viết code.

- **Gợi ý:**
  - Thứ tự test nên viết: `4200 → 100` → `3000 → 0` → `3600 → 50` → `2500 → 0` → `5000 → 100`.
  - Test `0 mV` sẽ làm lộ bug: `mv - 3000` với `mv < 3000` → **tràn số `u32`** → panic `attempt to subtract with overflow` (Bài 19).
- **Lời giải:** [exercises/s05_23_tdd_battery/src/main.rs](../exercises/s05_23_tdd_battery/src/main.rs)

```rust
//! Section 5 - Bài 23 - Bài tập: TDD hàm tính % pin Li-ion
//!
//! Đề: viết `battery_percent(mv: u32) -> u8`
//!   - 3000 mV (cạn)  → 0 %
//!   - 4200 mV (đầy)  → 100 %
//!   - ở giữa: tuyến tính (vd 3600 mV → 50 %)
//!   - < 3000 → 0 %, > 4200 → 100 % (kẹp lại, không âm, không vượt 100)
//!
//! Chạy test: cargo test -p s05_23_tdd_battery

const EMPTY_MV: u32 = 3000;
const FULL_MV: u32 = 4200;

fn battery_percent(mv: u32) -> u8 {
    let mv = mv.clamp(EMPTY_MV, FULL_MV); // kẹp vào [3000, 4200] → hết lo tràn số khi trừ
    ((mv - EMPTY_MV) * 100 / (FULL_MV - EMPTY_MV)) as u8 // kết quả luôn 0..=100 → `as u8` an toàn
}

fn main() {
    for mv in [2800, 3000, 3600, 3900, 4200, 4500] {
        println!("{mv} mV → {:3} %", battery_percent(mv));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_is_0_percent() {
        assert_eq!(battery_percent(3000), 0);
    }

    #[test]
    fn full_is_100_percent() {
        assert_eq!(battery_percent(4200), 100);
    }

    #[test]
    fn middle_is_50_percent() {
        assert_eq!(battery_percent(3600), 50);
    }

    #[test]
    fn below_empty_is_clamped_to_0() {
        assert_eq!(battery_percent(2500), 0);
        assert_eq!(battery_percent(0), 0); // trước khi kẹp: 0 - 3000 → tràn u32 → panic!
    }

    #[test]
    fn above_full_is_clamped_to_100() {
        assert_eq!(battery_percent(5000), 100);
    }
}
```
Output `cargo run`:
```
2800 mV →   0 %
3000 mV →   0 %
3600 mV →  50 %
3900 mV →  75 %
4200 mV → 100 %
4500 mV → 100 %
```
Output `cargo test`:
```
running 5 tests
test tests::above_full_is_clamped_to_100 ... ok
test tests::empty_is_0_percent ... ok
test tests::full_is_100_percent ... ok
test tests::middle_is_50_percent ... ok
test tests::below_empty_is_clamped_to_0 ... ok
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```
Điểm mấu chốt: **`clamp()` trước rồi mới trừ**. Chưa kẹp thì `0 - 3000` trên `u32` gây panic:
```
thread 'main' panicked at noclamp.rs:1:38:
attempt to subtract with overflow
```
(Trong C, `uint32_t` sẽ âm thầm quay vòng thành 4294964296 → % pin tính ra vô nghĩa.)

**Bài 3 (nâng cao, tự làm): thêm test cho Exercise-diy-5.** Tách phần tính toán của [s03_18_diy5_time](../exercises/s03_18_diy5_time/src/main.rs) thành hàm `fn to_hhmmss(total_seconds: u32) -> String` (dùng `format!`), rồi viết test cho `0 → "00:00:00"`, `3661 → "01:01:01"`, `86399 → "23:59:59"`. (Khóa học có bản mẫu: `niekiran-Rust/solutions/exercise-diy-5-with-test`. Bài sau sẽ học `#[should_panic]` để test trường hợp `86400`.)

### ❓ Quiz

**Câu 1.** Lệnh nào chạy toàn bộ unit test của một crate Rust?
A. `cargo run --test`  B. `cargo test`  C. `rustc --test`  D. Phải cài thêm thư viện test trước

**Câu 2.** Code trong `#[cfg(test)] mod tests { ... }` có nằm trong file binary khi chạy `cargo build --release` không?
A. Có  B. Không

**Câu 3.** Trong TDD, bước đầu tiên là gì?
A. Viết code hoàn chỉnh  B. Viết một test sẽ FAIL  C. Refactor  D. Test bằng tay trên board

**Câu 4.** Test gọi một hàm **chưa tồn tại**. `cargo test` cho kết quả gì?
A. Test pass  B. Test bị bỏ qua (ignored)  C. Lỗi compile `error[E0425]: cannot find function`  D. Panic lúc chạy

**Câu 5.** Đoạn test sau cho kết quả gì?
```rust
#[test]
fn t() { assert_eq!(7 / 2, 3); }
```
A. Pass  B. Fail vì 7/2 = 3.5

**Câu 6.** Thư viện chuẩn của Rust có sẵn tính năng **mocking** không?
A. Có  B. Không, phải dùng crate bên ngoài

**Câu 7.** Theo slide, các công ty thường chọn TDD hay TLD?
A. Luôn TDD  B. Luôn TLD  C. Kết hợp: TDD cho phần quan trọng, TLD cho phần cần tốc độ

**Câu 8.** Trong vòng TDD 3 của ví dụ ADC, vì sao phải viết `raw * VREF_MV / ADC_MAX` mà không viết `raw / ADC_MAX * VREF_MV`?
A. Cho đẹp  B. Chia số nguyên trước sẽ ra 0 (vd `2048 / 4095 = 0`) → mất độ chính xác  C. Để tránh lỗi compile

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Framework test có sẵn, tích hợp với Cargo |
| 2 | **B** | `#[cfg(test)]` = chỉ compile khi build để test (≈ `#ifdef UNIT_TEST`) |
| 3 | **B** | RED: test fail trước, rồi mới viết code để nó pass |
| 4 | **C** | Đây chính là trạng thái "RED" đầu tiên trong TDD (đã chạy thử ở mục 4) |
| 5 | **A** | Chia số nguyên cắt về phía 0 → `3` (Bài 19) |
| 6 | **B** | Ví dụ: crate `mockall` |
| 7 | **C** | Tranh luận TDD vs TLD chưa ngã ngũ, nên thực tế hay kết hợp |
| 8 | **B** | Phép chia số nguyên bỏ phần thập phân, nên phải nhân trước để giữ độ chính xác. Đây là bug test bắt được rất sớm |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Framework test | **Có sẵn**, không cài gì · chạy `cargo test` |
| Loại test | **Unit** (từng hàm) · **Integration** (nhiều phần ghép lại, thư mục `tests/`) · **Doc test** (ví dụ trong `///`) |
| Không có sẵn | **Mocking** → dùng crate ngoài |
| Cấu trúc test | `#[cfg(test)] mod tests { use super::*; #[test] fn ...() { assert_eq!(thực_tế, mong_đợi); } }` |
| TDD | 🔴 Viết test fail → 🟢 code vừa đủ để pass → 🔵 refactor → lặp lại |
| TLD | Code trước, test sau |
| Chọn gì | Kết hợp: TDD cho phần quan trọng (an toàn, tính toán), TLD cho phần cần nhanh |
| Embedded | **Tách logic khỏi phần cứng** → test logic trên PC bằng `cargo test` |

> 🔑 **Ý quan trọng nhất:** trong Rust, viết test **rẻ đến mức không có lý do để bỏ qua**: cùng file, không cài gì, một lệnh `cargo test`. Kết hợp với TDD, bạn bắt được bug (tràn số, chia sai thứ tự, input lỗi) **trên PC**, trước khi nạp lên board.

---

## Bài 24: Writing test cases

> Slide: `rust-part-1-...pdf` trang 108–109.

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Biết cách **tách code trong `main` thành các hàm nhỏ** để có thể test
- Hiểu `#[cfg(test)]`, `mod tests`, `#[test]` và vai trò của từng cái
- Biết tổ chức test bằng **module con** cho từng hàm
- Biết **lên kế hoạch test case**, kể cả trường hợp biên (corner case)

### 1. Bước 0: tách hàm để test được (TLD)
Code Exercise-diy-5 (Bài 18) viết **hết trong `main`**, nên không test được, vì không thể "gọi riêng" một phần của `main`.

Trong `main` đang làm **2 việc**:
```
main() ─┬─ Việc 1: đọc input từ bàn phím → đổi thành u32 (total_seconds)
        └─ Việc 2: total_seconds → giờ, phút, giây → in "HH:MM:SS"
```
Tách thành 2 hàm:
```rust
fn main() {
    let total_seconds = get_user_input();                                        // việc 1
    println!("Time in 24hr format is: {}", convert_seconds_to_24hr_format(total_seconds)); // việc 2
}

fn get_user_input() -> u32 { ... }
fn convert_seconds_to_24hr_format(total_seconds: u32) -> String { ... }
```
Đây là **TLD** (Test-Last Development, Bài 23): code có trước, giờ mới viết test.

**Quá trình tách `convert_seconds_to_24hr_format`** (theo giảng viên):
1. Tạo hàm rỗng `fn convert_seconds_to_24hr_format() { }`, rồi cắt và dán code vào.
2. Báo lỗi vì không có biến `total_seconds`. Biến này phải được **truyền từ ngoài vào**, nên thêm thành tham số `total_seconds: u32`.
3. Thay `println!` bằng **`format!`**, vì `format!` **trả về `String`** (Bài 5) thay vì in ra màn hình.
4. Ghi kiểu trả về `-> String`.

```rust
fn convert_seconds_to_24hr_format(total_seconds: u32) -> String {
    if total_seconds > 86_399 {
        panic!("Your input should be between 0 to 86,399");   // ≈ exit() trong C, nhưng có thông báo
    }
    ...
    let format_24hr = format!("{hours:02}:{minutes:02}:{seconds:02}");
    return format_24hr;
}
```

Hai lỗi nhỏ gặp trong bài:
| Code | Kết quả |
|---|---|
| `let 24hr_format = ...` | ⛔ `error: expected identifier, found '24hr_format'`: tên không được bắt đầu bằng số (Bài 13), đổi thành `format_24hr` |
| `return format_24hr;` ở dòng cuối | 🔧 Clippy cảnh báo `needless_return`: dòng cuối là expression thì bỏ `return` và `;` (Bài 20). Giảng viên giữ `return` để nhấn mạnh |

> 💡 **Embedded:** đây là kỹ thuật **"tách logic khỏi I/O"** ở Bài 23. `convert_seconds_to_24hr_format` không đụng bàn phím hay màn hình: nhận số, trả chuỗi, nên test được trên PC. Trong firmware, tương tự là tách "đọc thanh ghi RTC" khỏi "định dạng giờ để hiện lên LCD".

### 2. Chuẩn bị chỗ để viết test: `#[cfg(test)] mod tests`
```rust
#[cfg(test)]          // ① attribute: compile có điều kiện
mod tests {           // ② module chứa test
    // test cases goes here
}
```

**① `#[cfg(test)]`: attribute (thuộc tính)**
- Cú pháp attribute: `#[tên_attribute(đối_số)]`, gắn lên **item** ngay bên dưới (module, hàm, struct...).
- `cfg` = **configuration**: dùng cho **conditional compilation** (biên dịch có điều kiện).
- `test` là **predicate** (điều kiện): chỉ **đúng** khi đang chạy `cargo test`.
- Nghĩa: chỉ compile module `tests` khi chạy `cargo test`. `cargo build` **bỏ qua hoàn toàn**, nên test không nằm trong binary thật.

🆚 **So với C:**
```c
#ifdef UNIT_TEST          // ≈ #[cfg(test)]
void test_convert(void) { ... }
#endif
```
Khác biệt: trong C bạn phải **tự** định nghĩa `UNIT_TEST` trong Makefile/CMake. Còn `cargo test` **tự bật** `test`.

**Chứng minh `cargo build` bỏ qua module test** (bổ sung, đã chạy thử):
```rust
#[cfg(test)]
mod tests {
    #[test]
    fn uses_missing_function() {
        assert_eq!(this_function_does_not_exist(), 1);   // hàm KHÔNG tồn tại!
    }
}
```
| Lệnh | Kết quả |
|---|---|
| `cargo build` | ✅ **Thành công**: module test không được compile nên không thấy lỗi |
| `cargo test` | ⛔ `error[E0425]: cannot find function 'this_function_does_not_exist' in this scope` |

**② `mod tests`: module**
- `mod` tạo **module**: cách **tổ chức và đóng gói** code, gom các chức năng liên quan dưới một **tên phạm vi** (named scope).
- Giống **`namespace`** của C++/C#: tránh trùng tên, kiểm soát ai được nhìn thấy cái gì (visibility).
- Tên module dùng **`snake_case`**. Module sẽ học kỹ ở phần sau.

> 📖 Danh sách attribute: [Rust Reference → Attributes](https://doc.rust-lang.org/reference/attributes.html) (built-in attributes: `cfg`, `test`, `ignore`, `should_panic`, `allow`, `derive`...).

### 3. Viết test case: hàm có `#[test]`
```rust
#[cfg(test)]
mod tests {
    // Không phải test case: helper dùng chung cho các test
    fn helper_function() { }

    #[test]                       // ← Cargo coi hàm này là MỘT test case
    fn test_your_test_case_1() { }

    #[test]
    fn test_your_test_case_2() { }
}
```
- **Test case = hàm có `#[test]`**. `cargo test` chỉ chạy các hàm này.
- Hàm **không có** `#[test]` (helper) thì **không** bị chạy như test: dùng để chứa code dùng chung.
- Tên test nên **mô tả tình huống + kết quả mong đợi**, vd `test_when_total_seconds_is_zero_expected_00_00_00`. Khi fail, nhìn tên là biết ngay hỏng ở đâu.

### 4. Tổ chức: module con cho từng hàm
```rust
#[cfg(test)]
mod tests {
    mod time_format {        // test cho convert_seconds_to_24hr_format
        ...
    }
    mod user_input {         // test cho get_user_input (Bài 26)
        ...
    }
}
```
Kết quả `cargo test` hiện **đường dẫn đầy đủ**, nhóm theo hàm, rất dễ đọc:
```
test tests::time_format::test_when_total_seconds_is_zero_expected_00_00_00 ... ok
```

```
crate (main.rs)
 ├── main()
 ├── convert_seconds_to_24hr_format()   ◄─────────┐
 ├── get_user_input()                             │ cần "chỉ đường" để gọi (Bài 25)
 └── mod tests                                    │
      ├── mod time_format ── test_... ────────────┘
      └── mod user_input
```

### 5. Lên kế hoạch test case
Trước khi viết code test, **liệt kê các tình huống**, gồm cả **giá trị biên**:

| # | Input | Mong đợi | Loại |
|---|---|---|---|
| 1 | `0` | `"00:00:00"` | Biên dưới |
| 2 | `86400` | **panic** | Vừa vượt biên trên |
| 3 | `86399` | `"23:59:59"` | Biên trên (giây cuối cùng của ngày) |
| 4 | số âm | panic? | (Bài 25: hóa ra **không cần**!) |

> 💡 **Kỹ thuật chọn test: boundary value** (bổ sung). Bug thường nằm **ở biên**: `0`, `max`, `max + 1`, `min - 1`. Trong embedded: buffer đầy/rỗng, giá trị ADC `0`/`4095`, timer tràn...

### 6. 💻 Code đầy đủ
📄 [projects/s05_24_writing_test_cases/src/main.rs](../projects/s05_24_writing_test_cases/src/main.rs)

```rust
//! Section 5 - Bài 24: Writing test cases
//!
//! Exercise-diy-5 (đổi giây → HH:MM:SS) được tách thành các hàm nhỏ để unit test (TLD).
//!
//! Chạy:      echo 45296 | cargo run -q -p s05_24_writing_test_cases
//! Chạy test: cargo test -p s05_24_writing_test_cases

use std::io;

fn main() {
    let total_seconds = get_user_input();
    println!(
        "Time in 24hr format is: {}",
        convert_seconds_to_24hr_format(total_seconds)
    );
}

/// Chức năng 2: đổi tổng số giây → chuỗi "HH:MM:SS"
fn convert_seconds_to_24hr_format(total_seconds: u32) -> String {
    if total_seconds > 86_399 {
        panic!("Your input should be between 0 to 86,399");
    }

    let hours = total_seconds / 3600;
    let remaining_seconds = total_seconds % 3600;
    let minutes = remaining_seconds / 60;
    let seconds = remaining_seconds % 60;

    // let 24hr_format = ...
    //     ⛔ error: expected identifier, found `24hr_format`  (tên không được bắt đầu bằng số)
    let format_24hr = format!("{hours:02}:{minutes:02}:{seconds:02}");

    #[allow(clippy::needless_return)] // giữ `return` như bài giảng để nhấn mạnh giá trị trả về
    return format_24hr;
}

/// Chức năng 1: đọc input + đổi sang u32
/// (vẫn làm 2 việc một lúc: I/O + xử lý → khó test; Bài 26 sẽ tách ra)
fn get_user_input() -> u32 {
    let mut input = String::new();

    println!("Enter the time of the day in seconds(0 to 86,399):");
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    let total_seconds: u32 = input
        .trim()
        .parse()
        .expect("Input number only without any sign!");

    #[allow(clippy::needless_return)] // giữ `return` như bài giảng
    return total_seconds;
}

// ════════════════════════════════════════════════════════════════════
// Chỉ compile khi chạy `cargo test` — KHÔNG có trong binary của `cargo build`
#[cfg(test)]
mod tests {
    // Module con: gom test của hàm convert_seconds_to_24hr_format
    mod time_format {
        // Hàm cần test nằm ở gốc crate (ngoài module `tests`) → phải chỉ đường
        // (`super::super::` hay `crate::` — giải thích ở Bài 25)
        use crate::convert_seconds_to_24hr_format;

        // Kế hoạch test:
        // 1. total_seconds = 0      → "00:00:00"
        // 2. total_seconds = 86400  → phải panic        (Bài 25: #[should_panic])
        // 3. total_seconds = 86399  → "23:59:59"
        // 4. total_seconds âm       → phải panic        (Bài 25: hóa ra không cần!)

        #[test]
        fn test_when_total_seconds_is_zero_expected_00_00_00() {
            assert_eq!("00:00:00", convert_seconds_to_24hr_format(0));
        }

        #[test]
        fn test_when_total_seconds_is_86399_expected_23_59_59() {
            assert_eq!("23:59:59", convert_seconds_to_24hr_format(86_399));
        }

        #[test]
        fn test_some_middle_values() {
            check(3661, "01:01:01");
            check(45_296, "12:34:56");
            check(43_200, "12:00:00");
        }

        // Không có #[test] → KHÔNG phải test case, chỉ là hàm hỗ trợ (helper)
        fn check(total_seconds: u32, expected: &str) {
            assert_eq!(expected, convert_seconds_to_24hr_format(total_seconds));
        }
    }

    // Module con: gom test của phần đọc input (Bài 26)
    mod user_input {
        // Kế hoạch test cho get_user_input / parse_string_as_u32:
        // 1. nhập 0               → trả 0
        // 2. nhập số nguyên dương → trả đúng số đó
        // 3. nhập số âm           → panic
        // 4. nhập chữ             → panic
        // 5. nhập số > u32::MAX   → panic
    }
}
```

**Output** `echo 45296 | cargo run -q -p s05_24_writing_test_cases`:
```
Enter the time of the day in seconds(0 to 86,399):
Time in 24hr format is: 12:34:56
```

**Output** `cargo test -p s05_24_writing_test_cases`:
```
running 3 tests
test tests::time_format::test_some_middle_values ... ok
test tests::time_format::test_when_total_seconds_is_86399_expected_23_59_59 ... ok
test tests::time_format::test_when_total_seconds_is_zero_expected_00_00_00 ... ok
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

### 🏋️ Bài tập
**Bài 1:** thêm vào `time_format` test cho `3600 → "01:00:00"` và `59 → "00:00:59"`.
- **Lời giải:**
  ```rust
  #[test]
  fn test_one_hour() { assert_eq!("01:00:00", convert_seconds_to_24hr_format(3600)); }
  #[test]
  fn test_59_seconds() { assert_eq!("00:00:59", convert_seconds_to_24hr_format(59)); }
  ```
  Hoặc gọn hơn, dùng helper `check()` có sẵn trong code: `check(3600, "01:00:00"); check(59, "00:00:59");`.

**Bài 2 (embedded):** bạn có hàm firmware sau, đọc thanh ghi RTC rồi tự in ra UART. Hãy tách lại cho dễ test.
```rust
fn show_time() {
    let secs = read_rtc_register();             // phần cứng
    let h = secs / 3600; let m = secs % 3600 / 60; let s = secs % 60;
    uart_print(&format!("{h:02}:{m:02}:{s:02}"));  // phần cứng
}
```
- **Lời giải:** tách phần tính toán ra hàm thuần `fn format_time(secs: u32) -> String` (chính là `convert_seconds_to_24hr_format`). `show_time()` chỉ còn 2 dòng: `uart_print(&format_time(read_rtc_register()));`. Test viết cho `format_time`, chạy trên PC.

### ❓ Quiz
**Câu 1.** `#[cfg(test)]` làm gì?
A. Chạy module ngay khi build  B. Chỉ compile module khi chạy `cargo test`  C. Tắt cảnh báo trong module

**Câu 2.** Trong `mod tests`, hàm **không** có `#[test]` thì sao?
A. Lỗi compile  B. Vẫn chạy như test  C. Không phải test case, chỉ là helper

**Câu 3.** `cargo build` có báo lỗi khi test gọi một hàm không tồn tại không?
A. Có  B. Không

**Câu 4.** Vì sao phải tách code trong `main` thành hàm?
A. Cho đẹp  B. Test chỉ gọi được hàm, không gọi được "một phần của main"  C. Rust bắt buộc

**Câu 5.** Vì sao dùng `format!` thay `println!` trong `convert_seconds_to_24hr_format`?
A. Nhanh hơn  B. `format!` **trả về** `String` để test so sánh được, `println!` chỉ in ra màn hình

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | `cfg` = compile có điều kiện, predicate `test` |
| 2 | **C** | Chỉ hàm có `#[test]` mới là test case |
| 3 | **B** | Module bị bỏ qua hoàn toàn khi build (đã chạy thử ở mục 2) |
| 4 | **B** | Đơn vị của unit test là hàm |
| 5 | **B** | Test cần **giá trị trả về** để so với giá trị mong đợi |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Chuẩn bị | Tách `main` thành các hàm nhỏ, mỗi hàm một việc. Hàm trả về giá trị (`format!`), không tự in |
| `#[cfg(test)]` | Attribute compile có điều kiện, chỉ có khi `cargo test` (≈ `#ifdef UNIT_TEST`) |
| `mod tests` | Module chứa test. Có thể chia module con theo từng hàm |
| `#[test]` | Đánh dấu một hàm là test case. Hàm không có `#[test]` là helper |
| Kế hoạch test | Liệt kê tình huống, **ưu tiên giá trị biên** (`0`, `max`, `max + 1`) |

> 🔑 **Ý quan trọng nhất:** code muốn test được thì phải được **chia thành hàm nhận vào và trả ra giá trị**. Đó vừa là điều kiện để test, vừa là thiết kế tốt.

---

## Bài 25: Standard library assert macros

> Slide: `rust-part-1-...pdf` trang 110–113.

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Biết **macro** là gì và nhận diện bằng dấu `!`
- Dùng thành thạo `assert!`, `assert_eq!`, `assert_ne!`, `debug_assert!`
- Dùng `#[should_panic]` và `#[should_panic(expected = "...")]` để test trường hợp phải panic
- Gọi hàm ở module cha bằng `super::` / `super::super::` / `crate::`

### 1. Macro: tên kết thúc bằng `!`
- Thấy `tên!` là **macro**: `println!`, `format!`, `write!`, `assert!`...
- Macro = **code sinh ra code** lúc compile. Cách **mở rộng ngôn ngữ** mà không cần sửa compiler (sẽ có section riêng về macro).
- Tra cứu: [doc.rust-lang.org/std](https://doc.rust-lang.org/std/) → tìm `assert`.

🆚 Giống `#define` của C ở chỗ đều được "mở rộng" trước khi chạy. Nhưng macro Rust **hiểu cú pháp và kiểu**, không phải thay thế chuỗi thô. Ví dụ không có bẫy kiểu `#define SQ(x) x*x` → `SQ(1+2) = 5`.

### 2. Các macro assert
| Macro | Panic khi | Có trong bản release? |
|---|---|---|
| `assert!(expr)` | `expr` là `false` | ✅ **Có** |
| `assert!(expr, "msg {}", x)` | như trên, kèm thông báo tự viết | ✅ Có |
| `assert_eq!(left, right)` | `left != right` | ✅ Có |
| `assert_ne!(left, right)` | `left == right` | ✅ Có |
| `debug_assert!(expr)` | `expr` là `false` | ❌ **Không**: bị bỏ khi build `--release` |
| `debug_assert_eq!` / `debug_assert_ne!` | như bản không `debug_` | ❌ Không |

**`assert_eq!` khi fail** in ra cả 2 vế (đã chạy thử):
```
assertion `left == right` failed: x phải bằng x + 1 (không thể!)
  left: 2
 right: 3
```
- Hai tham số gọi là **left** và **right**, **không phải** "expected" và "actual". Macro chỉ so sánh bằng nhau, **thứ tự không quan trọng**.
- Quy ước thường gặp: viết **expected trước** (`assert_eq!("00:00:00", convert(0))`). Giảng viên theo quy ước này.

**`assert_ne!` khi fail:**
```
assertion `left != right` failed: x không được bằng 2
  left: 2
 right: 2
```

### 3. ⭐ `assert!` vs `debug_assert!`: debug và release
Chạy thử cùng một code `debug_assert!(false, ...)` ở 2 chế độ build:

| | `cargo run` (debug) | `cargo run --release` |
|---|---|---|
| `assert!(false, ...)` | panic | **panic** |
| `debug_assert!(false, ...)` | panic | **bị bỏ qua**, chạy tiếp |

```
cargo run (debug)                       cargo run --release
[3] Đang chạy bản: debug                [3] Đang chạy bản: release
thread 'main' panicked at ...           [3] Qua được debug_assert!(false) → vì đây là bản RELEASE
config không hợp lệ (debug_assert!)
```

🆚 **So với C `assert.h`:**
| C | Rust |
|---|---|
| `assert(x)`: **mất** khi định nghĩa `NDEBUG` (thường có trong bản release) | ≈ `debug_assert!` |
| (không có sẵn) | `assert!`: **luôn** kiểm tra |

> 💡 **Embedded: chọn cái nào?**
> - `assert!`: điều kiện **an toàn** phải luôn đúng, kể cả ngoài thực tế: index buffer, giới hạn PWM, trạng thái state machine không hợp lệ. Panic → `panic_handler` → đưa hệ thống về trạng thái an toàn.
> - `debug_assert!`: kiểm tra **tốn thời gian**, chỉ cần khi phát triển: kiểm tra toàn bộ buffer, kiểm tra trong ISR chạy 10 kHz. Bản release không tốn CPU.

### 4. `#[should_panic]`: test trường hợp PHẢI panic
```rust
#[test]
#[should_panic]                          // pass nếu hàm panic (bất kể thông báo gì)
fn test_when_total_seconds_is_86400_function_must_panic() {
    super::super::convert_seconds_to_24hr_format(86_400);
}

#[test]
#[should_panic(expected = "should be between 0 to 86,399")]   // + thông báo phải CHỨA chuỗi này
fn test_..._panic_message_matches() { ... }
```
- Đây là **attribute**, không phải macro (không có `!`).
- `expected` so sánh **chuỗi con** (substring): thông báo panic **chứa** chuỗi đó là pass, không cần khớp toàn bộ.

Các tình huống (đã chạy thử):
| Tình huống | Kết quả |
|---|---|
| Hàm panic, có `#[should_panic]` | ✅ `... - should panic ... ok` |
| `expected` là chuỗi con của thông báo | ✅ ok |
| `expected = "Invalid seconds"` (không phải chuỗi con) | ❌ FAILED: `panic did not contain expected string` + in ra `panic message` và `expected substring` |
| Hàm **không** panic | ❌ FAILED: `note: test did not panic as expected` |

> 💡 Nên dùng `expected`: nếu hàm panic vì **lý do khác** (vd tràn số chứ không phải kiểm tra biên), test không có `expected` vẫn pass, tức là pass nhầm.

### 5. Gọi hàm ở module khác: `super::` và `crate::`
Test nằm trong `tests::time_format`, còn hàm nằm ở **gốc crate**:
```
crate (gốc)  ← convert_seconds_to_24hr_format ở đây
 └── tests            ← super của time_format
      └── time_format ← test đang ở đây
```
| Cách viết | Kết quả |
|---|---|
| `convert_seconds_to_24hr_format(0)` | ⛔ không tìm thấy |
| `super::convert_seconds_to_24hr_format(0)` | ⛔ `error[E0425]: cannot find function ... in module 'super'` (lên 1 cấp mới tới `tests`) |
| `super::super::convert_seconds_to_24hr_format(0)` | ✅ **đường dẫn tương đối**: lên 2 cấp |
| `crate::convert_seconds_to_24hr_format(0)` | ✅ **đường dẫn tuyệt đối**: từ gốc crate (bổ sung) |
| `use super::super::convert_seconds_to_24hr_format;` ở đầu module | ✅ import một lần, sau đó gọi thẳng tên |

- `super` = **module cha** của module hiện tại. `::` là toán tử phân giải phạm vi (giống C++).
- 🆚 Giống đường dẫn thư mục: `super` ≈ `..`, `crate` ≈ `/`.

### 6. Test số âm: không cần viết!
```rust
super::super::convert_seconds_to_24hr_format(-30000);
// ⛔ error[E0600]: cannot apply unary operator `-` to type `u32`
```
Tham số là `u32` nên **compiler chặn luôn**, không compile được, tức là không cần test. **Lỗi về kiểu được loại bỏ ngay ở bước compile.**

🆚 Trong C, `void f(uint32_t x); f(-30000);` compile được: `-30000` âm thầm thành `4294937296`. Lúc đó **bắt buộc** phải có test.

### 7. ⚠️ Bẫy: `warning: function is never used` (bổ sung)
Nếu hàm **chỉ** được test gọi, còn `main` không dùng, thì `cargo build` sẽ cảnh báo `dead_code`, vì lúc build module test không tồn tại. Cách xử lý: hàm phải thật sự được dùng trong chương trình (như code mẫu), hoặc chuyển sang crate thư viện (`lib.rs`, học sau).

### 8. 💻 Code đầy đủ
📄 [projects/s05_25_assert_macros/src/main.rs](../projects/s05_25_assert_macros/src/main.rs)

```rust
//! Section 5 - Bài 25: Standard library assert macros
//!
//! Chạy (debug):   cargo run -q -p s05_25_assert_macros             → debug_assert! panic
//! Chạy (release): cargo run -q -p s05_25_assert_macros --release   → debug_assert! bị bỏ
//! Chạy test:      cargo test -p s05_25_assert_macros
//! Test bị ignore: cargo test -p s05_25_assert_macros -- --ignored  (2 test cố ý FAIL để xem thông báo)

fn main() {
    // ── 1. assert!(điều_kiện, "thông báo tùy chọn") ─────────────────
    let sensor_ok = true;
    assert!(sensor_ok, "sensor init failed!"); // true → không làm gì, chạy tiếp
    println!("[1] assert!(true) → chạy tiếp");

    // ── 2. assert_eq! / assert_ne! ──────────────────────────────────
    let x = 2;
    assert_eq!(x, 1 + 1); // left == right → OK
    assert_ne!(x, 3); // left != right → OK
    println!("[2] assert_eq!(2, 1 + 1) và assert_ne!(2, 3) → OK");

    // Hàm được test bên dưới (nếu main không gọi → warning: function is never used)
    println!(
        "[2] 45296 giây = {}",
        convert_seconds_to_24hr_format(45_296)
    );

    // ── 3. debug_assert!: CHỈ có trong bản debug ────────────────────
    let profile = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };
    println!("[3] Đang chạy bản: {profile}");
    let config_valid = false;
    debug_assert!(config_valid, "config không hợp lệ (debug_assert!)");
    println!("[3] Qua được debug_assert!(false) → vì đây là bản RELEASE");
}

/// Hàm cần test (lấy từ Exercise-diy-5)
fn convert_seconds_to_24hr_format(total_seconds: u32) -> String {
    if total_seconds > 86_399 {
        panic!("Your input should be between 0 to 86,399");
    }
    let hours = total_seconds / 3600;
    let minutes = total_seconds % 3600 / 60;
    let seconds = total_seconds % 60;
    format!("{hours:02}:{minutes:02}:{seconds:02}")
}

#[cfg(test)]
mod tests {
    mod time_format {
        // Đường dẫn tương đối: super = module cha
        //   time_format ──super──► tests ──super──► (gốc crate: có hàm convert...)
        // super::convert_seconds_to_24hr_format(0)
        //   ⛔ error[E0425]: cannot find function `convert_seconds_to_24hr_format` in module `super`

        #[test]
        fn test_when_total_seconds_is_zero_expected_00_00_00() {
            assert_eq!("00:00:00", super::super::convert_seconds_to_24hr_format(0));
        }

        // should_panic KHÔNG kiểm tra thông báo: chỉ cần panic là pass
        #[test]
        #[should_panic]
        fn test_when_total_seconds_is_86400_function_must_panic() {
            super::super::convert_seconds_to_24hr_format(86_400);
        }

        // should_panic + expected: thông báo panic phải CHỨA chuỗi con này
        #[test]
        #[should_panic(expected = "should be between 0 to 86,399")]
        fn test_when_total_seconds_is_86400_panic_message_matches() {
            super::super::convert_seconds_to_24hr_format(86_400);
        }

        #[test]
        fn test_when_total_seconds_is_86399_expected_23_59_59() {
            // Đường dẫn tuyệt đối (bổ sung): crate = gốc crate, không cần đếm số super
            assert_eq!("23:59:59", crate::convert_seconds_to_24hr_format(86_399));
        }

        // Số âm: không cần test — không compile được
        // super::super::convert_seconds_to_24hr_format(-30000);
        //   ⛔ error[E0600]: cannot apply unary operator `-` to type `u32`

        // ── Các test cố ý FAIL (bị #[ignore] để không làm hỏng `cargo test`) ──
        #[test]
        #[ignore = "cố ý fail: expected không phải chuỗi con của thông báo panic"]
        #[should_panic(expected = "Invalid seconds")]
        fn demo_should_panic_wrong_message() {
            super::super::convert_seconds_to_24hr_format(86_400);
        }

        #[test]
        #[ignore = "cố ý fail: assert_eq! với 2 giá trị khác nhau"]
        fn demo_assert_eq_fails() {
            let x = 2;
            assert_eq!(x, x + 1, "x phải bằng x + 1 (không thể!)");
        }
    }
}
```

**Output** `cargo run -q -p s05_25_assert_macros` (debug):
```
[1] assert!(true) → chạy tiếp
[2] assert_eq!(2, 1 + 1) và assert_ne!(2, 3) → OK
[2] 45296 giây = 12:34:56
[3] Đang chạy bản: debug

thread 'main' (7660) panicked at projects\s05_25_assert_macros\src\main.rs:34:5:
config không hợp lệ (debug_assert!)
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
(exit code = 101)
```

**Output** `cargo run -q -p s05_25_assert_macros --release`:
```
[1] assert!(true) → chạy tiếp
[2] assert_eq!(2, 1 + 1) và assert_ne!(2, 3) → OK
[2] 45296 giây = 12:34:56
[3] Đang chạy bản: release
[3] Qua được debug_assert!(false) → vì đây là bản RELEASE
```

**Output** `cargo test -p s05_25_assert_macros`:
```
running 6 tests
test tests::time_format::demo_assert_eq_fails ... ignored, cố ý fail: assert_eq! với 2 giá trị khác nhau
test tests::time_format::demo_should_panic_wrong_message ... ignored, cố ý fail: expected không phải chuỗi con của thông báo panic
test tests::time_format::test_when_total_seconds_is_86399_expected_23_59_59 ... ok
test tests::time_format::test_when_total_seconds_is_zero_expected_00_00_00 ... ok
test tests::time_format::test_when_total_seconds_is_86400_panic_message_matches - should panic ... ok
test tests::time_format::test_when_total_seconds_is_86400_function_must_panic - should panic ... ok
test result: ok. 4 passed; 0 failed; 2 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

**Output** `cargo test -p s05_25_assert_macros -- --ignored` (2 test cố ý fail để xem thông báo):
```
running 2 tests
test tests::time_format::demo_should_panic_wrong_message - should panic ... FAILED
test tests::time_format::demo_assert_eq_fails ... FAILED
failures:
---- tests::time_format::demo_should_panic_wrong_message stdout ----
thread 'tests::time_format::demo_should_panic_wrong_message' (10520) panicked at projects\s05_25_assert_macros\src\main.rs:41:9:
Your input should be between 0 to 86,399
note: panic did not contain expected string
      panic message: "Your input should be between 0 to 86,399"
 expected substring: "Invalid seconds"
---- tests::time_format::demo_assert_eq_fails stdout ----
thread 'tests::time_format::demo_assert_eq_fails' (14424) panicked at projects\s05_25_assert_macros\src\main.rs:98:13:
assertion `left == right` failed: x phải bằng x + 1 (không thể!)
  left: 2
 right: 3
failures:
    tests::time_format::demo_assert_eq_fails
    tests::time_format::demo_should_panic_wrong_message
test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 4 filtered out; finished in 0.00s
```

### 🏋️ Bài tập
**Bài 1:** viết test cho `convert_seconds_to_24hr_format(86_399)` dùng `assert_ne!` để kiểm tra kết quả **khác** `"24:00:00"`.
- **Lời giải:** `assert_ne!("24:00:00", super::super::convert_seconds_to_24hr_format(86_399));`

**Bài 2 (embedded):** hàm đặt duty cycle PWM: `fn set_duty(percent: u8) -> u16` trả về giá trị thanh ghi `percent * 10` (thang 0..1000). Nếu `percent > 100` thì **panic** với thông báo `"duty out of range"`. Viết hàm và 3 test: `0 → 0`, `100 → 1000`, `101 → panic` (có `expected`).
- **Lời giải:**
  ```rust
  fn set_duty(percent: u8) -> u16 {
      assert!(percent <= 100, "duty out of range: {percent}");
      u16::from(percent) * 10
  }

  #[cfg(test)]
  mod tests {
      use super::set_duty;
      #[test] fn zero() { assert_eq!(0, set_duty(0)); }
      #[test] fn full() { assert_eq!(1000, set_duty(100)); }
      #[test]
      #[should_panic(expected = "duty out of range")]
      fn over_100_panics() { set_duty(101); }
  }
  ```
  Ở đây dùng `assert!` chứ không phải `debug_assert!`, vì đây là kiểm tra **an toàn** phải có cả trong firmware release. `u16::from(percent)` để `100 * 10` không tràn `u8`.

### ❓ Quiz
**Câu 1.** `debug_assert!(false)` trong bản `--release`?
A. Panic  B. Bị bỏ qua  C. Lỗi compile

**Câu 2.** `assert_eq!(a, b)`: tham số nào là "expected"?
A. `a`  B. `b`  C. Không quy định, macro chỉ so sánh bằng nhau

**Câu 3.** Thông báo panic là `"Your input should be between 0 to 86,399"`. Test nào **pass**?
A. `#[should_panic(expected = "between 0 to")]`  B. `#[should_panic(expected = "Invalid seconds")]`

**Câu 4.** Test có `#[should_panic]` nhưng hàm **không** panic thì sao?
A. Pass  B. FAILED: `test did not panic as expected`

**Câu 5.** Test ở `tests::time_format`, hàm ở gốc crate. Cách nào **sai**?
A. `super::super::f()`  B. `crate::f()`  C. `super::f()`

**Câu 6.** Vì sao không cần test "truyền số âm vào hàm nhận `u32`"?
A. Lười  B. Compiler không cho compile (`E0600`)  C. Rust tự đổi thành 0

**Câu 7.** `#[should_panic]` là gì?
A. Macro  B. Attribute

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | `debug_` chỉ có trong bản debug (giống `assert()` của C khi có `NDEBUG`) |
| 2 | **C** | Gọi là left/right. Quy ước thường để expected trước |
| 3 | **A** | `expected` so chuỗi **con** |
| 4 | **B** | Đã chạy thử ở mục 4 |
| 5 | **C** | `super` chỉ lên 1 cấp, tới module `tests` |
| 6 | **B** | Lỗi kiểu bị chặn lúc compile |
| 7 | **B** | Không có `!` → không phải macro |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Macro | Tên kết thúc bằng `!`, sinh code lúc compile |
| `assert!` / `assert_eq!` / `assert_ne!` | Sai thì panic. **Luôn có**, kể cả release |
| `debug_assert!` | Chỉ có ở bản **debug** (≈ `assert()` của C) |
| `assert_eq!` | left/right, không phân biệt thứ tự. Khi fail in cả 2 vế |
| `#[should_panic]` | Test pass khi code **panic** · `expected = "..."` so **chuỗi con** |
| Đường dẫn | `super::` = module cha · `super::super::` = ông · `crate::` = gốc crate |
| Lỗi kiểu | Không cần test, compiler đã chặn (`u32` không nhận số âm) |

> 🔑 **Ý quan trọng nhất:** `assert!` là kiểm tra an toàn **luôn bật**, `debug_assert!` là kiểm tra **chỉ lúc phát triển**. Còn `#[should_panic(expected = ...)]` giúp test **cả đường lỗi**, không chỉ đường đúng.

---

## Bài 26: Writing test cases contd.

> Slide: `rust-part-1-...pdf` trang 114–115.

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Hiểu **separation of concerns** (tách biệt trách nhiệm) và vì sao nó giúp test được
- Hiểu từng dòng code đọc input: `String::new`, `io::stdin`, `read_line`, `expect`, `trim`, `parse`, `use`
- Liệt kê và viết đủ **7 test case** cho phần xử lý input
- Dùng `#[ignore]`, `cargo test -- --ignored`, `-- --include-ignored`

### 1. Vấn đề: `get_user_input()` làm 2 việc
```
get_user_input() ─┬─ I/O: đọc bàn phím      ← khó test (cần người gõ)
                  └─ Xử lý: chuỗi → u32      ← logic, đáng test
```
**Gắn chặt** (coupling) I/O với xử lý khiến hàm **khó test, khó bảo trì**.

### 2. Separation of concerns: tách thành 2 hàm
```rust
fn read_from_stdin() -> String { ... }             // chỉ I/O
fn parse_string_as_u32(input: String) -> u32 { ... } // chỉ xử lý, test được!

fn get_user_input() -> u32 {
    return parse_string_as_u32(read_from_stdin());  // ghép lại
}
```
```
            ┌─────────────────┐  String   ┌──────────────────────┐  u32
bàn phím ──►│ read_from_stdin │──────────►│ parse_string_as_u32  │──────►
            └─────────────────┘           └──────────────────────┘
               khó test                     ✅ test bằng chuỗi giả: "0\r\n", "abc\r\n"...
```
Lợi ích: code **sạch hơn, module hóa hơn, dễ test và dễ bảo trì**.

> 💡 **Embedded:** cùng một ý tưởng khi xử lý **lệnh AT / frame UART**. Hàm nhận byte từ UART (ISR, DMA) là một chuyện; hàm `parse_command(&[u8]) -> Command` là chuyện khác, và test được trên PC bằng chuỗi giả `b"AT+RST\r\n"`.

### 3. Giải thích từng dòng đọc input
```rust
use std::io;                              // ①

fn read_from_stdin() -> String {
    let mut input = String::new();        // ②
    io::stdin()                           // ③
        .read_line(&mut input)            // ④
        .expect("Failed to read line");   // ⑤
    return input;
}

fn parse_string_as_u32(input: String) -> u32 {
    input
        .trim()                           // ⑥
        .parse()                          // ⑦
        .expect("Input number only without any sign!")   // ⑧
}
```
| # | Code | Ý nghĩa | C tương đương |
|---|---|---|---|
| ① | `use std::io;` | Đưa module `io` của thư viện chuẩn vào scope → viết `io::stdin()` thay cho `std::io::stdin()`. Đặt ở **đầu file** | `#include <stdio.h>` |
| ② | `String::new()` | Tạo chuỗi **rỗng**. `new` là **associated function** của kiểu `String` (học ở struct) | `char buf[64] = "";` |
| ③ | `io::stdin()` | Trả về **handle** tới standard input | `stdin` |
| ④ | `.read_line(&mut input)` | Đọc đến khi nhấn **Enter**, **nối** vào `input`, **kèm** ký tự xuống dòng (`"\r\n"` trên Windows, `"\n"` trên Linux) | `fgets(buf, sizeof buf, stdin)` |
| ⑤ | `.expect("...")` | I/O có thể lỗi. Lỗi thì **panic** với thông báo này | `if (!fgets(...)) { abort(); }` |
| ⑥ | `.trim()` | Bỏ khoảng trắng, `\t`, `\n`, `\r` ở **2 đầu** | `strcspn` + tự viết |
| ⑦ | `.parse()` | Thử đổi chuỗi thành số. Kiểu đích (`u32`) **suy ra** từ kiểu trả về của hàm | `strtoul()` |
| ⑧ | `.expect("...")` | Parse lỗi (chữ, dấu `-`, quá lớn...) thì panic | tự kiểm tra `errno`, `endptr` |

### 4. Lên kế hoạch 7 test case cho `parse_string_as_u32`
Kết quả thật của `"...".trim().parse::<u32>()` (đã chạy thử):

| # | Người dùng nhập | Chuỗi nhận được | `parse::<u32>()` | Test mong đợi |
|---|---|---|---|---|
| 1 | `0` | `"0\r\n"` | `Ok(0)` | trả `0` |
| 2 | `45296` | `"45296\r\n"` | `Ok(45296)` | trả `45296` |
| 3 | `-5` | `"-5\r\n"` | `Err(InvalidDigit)` | **panic** |
| 4 | `3.5` | `"3.5\r\n"` | `Err(InvalidDigit)` | **panic** |
| 5 | `abc` | `"abc\r\n"` | `Err(InvalidDigit)` | **panic** |
| 6 | (chỉ Enter) | `"\r\n"` | `Err(Empty)` | **panic** |
| 7 | `4294967296` | `"4294967296\r\n"` | `Err(PosOverflow)` | **panic** |

`u32::MAX = 4_294_967_295` (tra trong [doc của `u32`](https://doc.rust-lang.org/std/primitive.u32.html), mục *Associated Constants*). Test 7 dùng `MAX + 1`.

> 📝 Giảng viên viết `"0\n\r"`. Thứ tự đúng của Windows là `"\r\n"`, nhưng `trim()` bỏ được cả hai nên kết quả như nhau.

### 5. Lỗi `String` vs `&str` khi viết test
```rust
assert_eq!(0, parse_string_as_u32("0\n\r"));
// ⛔ error[E0308]: mismatched types — expected `String`, found `&str`
assert_eq!(0, parse_string_as_u32("0\n\r".to_string()));   // ✅
```
- `"..."` trong code là **`&str`** (string slice: tham chiếu tới chuỗi có sẵn), còn hàm đòi **`String`** (chuỗi sở hữu, trên heap).
- `.to_string()` tạo một `String` mới từ `&str`.
- Hai kiểu này học kỹ ở phần String. Ghi chú trước: hàm chỉ **đọc** chuỗi thì nên nhận `&str`, như code ở Bài 24.

### 6. `#[ignore]`: tạm bỏ qua một test
```rust
#[test]
#[should_panic]
#[ignore]                 // cargo test sẽ KHÔNG chạy test này
fn test_user_enters_number_greater_than_u32_max_function_must_panic() { ... }
```
| Lệnh | Chạy test nào |
|---|---|
| `cargo test` | Mọi test **trừ** test `#[ignore]` (báo `1 ignored`) |
| `cargo test -- --ignored` | **Chỉ** test `#[ignore]` |
| `cargo test -- --include-ignored` | **Tất cả** |

- Dấu `--` ngăn cách: phần **trước** là tham số cho **cargo**, phần **sau** là tham số cho **chương trình test**.
- Có thể ghi lý do: `#[ignore = "chạy lâu, cần phần cứng"]`, lý do sẽ hiện trong kết quả (xem Bài 25).

> 💡 **Embedded:** `#[ignore]` hợp với test **chạy lâu** (fuzz hàng triệu giá trị) hoặc test **cần phần cứng thật** (cắm board, chạy `-- --ignored` khi cần).

### 7. 💻 Code đầy đủ
📄 [projects/s05_26_writing_test_cases_contd/src/main.rs](../projects/s05_26_writing_test_cases_contd/src/main.rs)

```rust
//! Section 5 - Bài 26: Writing test cases contd.
//!
//! Tách get_user_input() thành 2 hàm (separation of concerns) rồi unit test phần parse.
//!
//! Chạy:              echo 45296 | cargo run -q -p s05_26_writing_test_cases_contd
//! Chạy test:         cargo test -p s05_26_writing_test_cases_contd
//! Chỉ test ignored:  cargo test -p s05_26_writing_test_cases_contd -- --ignored
//! Chạy TẤT CẢ:       cargo test -p s05_26_writing_test_cases_contd -- --include-ignored

use std::io; // đưa module io của thư viện chuẩn vào scope → viết io::stdin() thay vì std::io::stdin()

fn main() {
    let total_seconds = get_user_input();
    println!(
        "Time in 24hr format is: {}",
        convert_seconds_to_24hr_format(total_seconds)
    );
}

fn convert_seconds_to_24hr_format(total_seconds: u32) -> String {
    if total_seconds > 86_399 {
        panic!("Your input should be between 0 to 86,399");
    }
    let hours = total_seconds / 3600;
    let remaining_seconds = total_seconds % 3600;
    let minutes = remaining_seconds / 60;
    let seconds = remaining_seconds % 60;
    format!("{hours:02}:{minutes:02}:{seconds:02}")
}

/// Việc 1: I/O — đọc 1 dòng từ bàn phím (khó test tự động)
#[allow(clippy::needless_return)] // giữ `return` như bài giảng
fn read_from_stdin() -> String {
    let mut input = String::new(); // String rỗng, `mut` vì read_line sẽ ghi vào
    println!("Enter the time of the day in seconds(0 to 86,399):");
    io::stdin() // handle tới standard input
        .read_line(&mut input) // đọc tới Enter, NỐI vào input (kèm "\r\n" / "\n")
        .expect("Failed to read line"); // lỗi I/O → panic với thông báo này
    return input;
}

/// Việc 2: xử lý — chuỗi → u32 (logic thuần, dễ test)
#[allow(clippy::needless_pass_by_value)] // giữ `String` như bài giảng (Rust "chuẩn" sẽ nhận &str)
fn parse_string_as_u32(input: String) -> u32 {
    input
        .trim() // bỏ khoảng trắng, \t, \n, \r ở 2 đầu
        .parse() // chuỗi → u32 (kiểu đích lấy từ kiểu trả về của hàm)
        .expect("Input number only without any sign!") // parse lỗi → panic
}

/// Ghép 2 việc lại
#[allow(clippy::needless_return)]
fn get_user_input() -> u32 {
    return parse_string_as_u32(read_from_stdin());
}

#[cfg(test)]
mod tests {
    mod time_format {
        #[test]
        fn test_when_total_seconds_is_zero_expected_00_00_00() {
            assert_eq!("00:00:00", super::super::convert_seconds_to_24hr_format(0));
        }

        #[test]
        #[should_panic(expected = "should be between 0 to 86,399")]
        fn test_when_total_seconds_is_86400_function_must_panic() {
            super::super::convert_seconds_to_24hr_format(86_400);
        }

        #[test]
        fn test_when_total_seconds_is_86399_expected_23_59_59() {
            assert_eq!(
                "23:59:59",
                super::super::convert_seconds_to_24hr_format(86_399)
            );
        }
    }

    mod parse_user_input {
        use super::super::parse_string_as_u32; // import 1 lần, khỏi viết super::super:: mỗi chỗ

        // 1) nhập 0 → trả 0
        #[test]
        fn test_user_enters_zero_function_must_return_zero() {
            // parse_string_as_u32("0\n\r");
            //   ⛔ error[E0308]: mismatched types — expected `String`, found `&str`
            assert_eq!(0, parse_string_as_u32("0\n\r".to_string())); // &str → String
        }

        // 2) nhập số nguyên dương → trả đúng số đó
        #[test]
        fn test_user_enters_whole_number_function_must_return_whole_number() {
            assert_eq!(45_296, parse_string_as_u32("45296\r\n".to_string()));
        }

        // 3) nhập số âm → panic
        #[test]
        #[should_panic(expected = "Input number only")]
        fn test_user_enters_negative_number_function_must_panic() {
            parse_string_as_u32("-30000\r\n".to_string());
        }

        // 4) nhập số thập phân → panic
        #[test]
        #[should_panic]
        fn test_user_enters_decimal_number_function_must_panic() {
            parse_string_as_u32("3.5\r\n".to_string());
        }

        // 5) nhập ký tự không phải chữ số → panic
        #[test]
        #[should_panic]
        fn test_user_enters_non_digit_characters_function_must_panic() {
            parse_string_as_u32("abc\r\n".to_string());
        }

        // 6) không nhập gì, chỉ nhấn Enter → panic
        #[test]
        #[should_panic]
        fn test_user_enters_nothing_function_must_panic() {
            parse_string_as_u32("\r\n".to_string());
        }

        // 7) nhập số > u32::MAX (4_294_967_295) → panic
        #[test]
        #[should_panic]
        #[ignore] // bị bỏ qua khi chạy `cargo test` bình thường
        fn test_user_enters_number_greater_than_u32_max_function_must_panic() {
            let some_big_number_as_string = "4294967296\n\r".to_string(); // u32::MAX + 1
            parse_string_as_u32(some_big_number_as_string);
        }
    }
}
```

**Output** `echo 45296 | cargo run -q -p s05_26_writing_test_cases_contd`:
```
Enter the time of the day in seconds(0 to 86,399):
Time in 24hr format is: 12:34:56
```

**Output** `cargo test -p s05_26_writing_test_cases_contd`:
```
running 10 tests
test tests::parse_user_input::test_user_enters_number_greater_than_u32_max_function_must_panic ... ignored
test tests::parse_user_input::test_user_enters_whole_number_function_must_return_whole_number ... ok
test tests::time_format::test_when_total_seconds_is_86399_expected_23_59_59 ... ok
test tests::parse_user_input::test_user_enters_non_digit_characters_function_must_panic - should panic ... ok
test tests::parse_user_input::test_user_enters_nothing_function_must_panic - should panic ... ok
test tests::parse_user_input::test_user_enters_decimal_number_function_must_panic - should panic ... ok
test tests::time_format::test_when_total_seconds_is_86400_function_must_panic - should panic ... ok
test tests::parse_user_input::test_user_enters_zero_function_must_return_zero ... ok
test tests::time_format::test_when_total_seconds_is_zero_expected_00_00_00 ... ok
test tests::parse_user_input::test_user_enters_negative_number_function_must_panic - should panic ... ok
test result: ok. 9 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

**Output** `cargo test -p s05_26_writing_test_cases_contd -- --include-ignored` (dòng cuối):
```
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

### 🏋️ Bài tập
**Bài 1:** thêm test: người dùng nhập có khoảng trắng và tab `" 12 \t\r\n"` thì trả `12`.
- **Lời giải:** `assert_eq!(12, parse_string_as_u32(" 12 \t\r\n".to_string()));`: pass, vì `trim()` bỏ mọi khoảng trắng ở 2 đầu (đã kiểm tra ở bảng mục 4: `Ok(12)`).

**Bài 2 (embedded): parser lệnh UART.** Viết `fn parse_led_command(input: &str) -> bool` cho lệnh `"LED ON\r\n"` → `true`, `"LED OFF\r\n"` → `false`, lệnh khác → panic `"unknown command"`. Viết 4 test (ON, OFF, có khoảng trắng thừa, lệnh lạ).
- **Lời giải:**
  ```rust
  fn parse_led_command(input: &str) -> bool {
      match input.trim() {
          "LED ON" => true,
          "LED OFF" => false,
          other => panic!("unknown command: {other}"),
      }
  }

  #[cfg(test)]
  mod tests {
      use super::parse_led_command;
      #[test] fn on()  { assert!(parse_led_command("LED ON\r\n")); }
      #[test] fn off() { assert!(!parse_led_command("LED OFF\r\n")); }
      #[test] fn spaces() { assert!(parse_led_command("  LED ON  \r\n")); }
      #[test]
      #[should_panic(expected = "unknown command")]
      fn unknown() { parse_led_command("LED BLINK\r\n"); }
  }
  ```
  (`match` sẽ học sau. Ở đây hiểu như `switch` trên chuỗi.) Hàm nhận `&str`, nên test truyền thẳng `"..."` mà không cần `.to_string()`.

### ❓ Quiz
**Câu 1.** "Separation of concerns" trong bài này là gì?
A. Tách I/O (đọc bàn phím) khỏi xử lý (parse) thành 2 hàm  B. Tách test ra file khác

**Câu 2.** `read_line` trả chuỗi kèm gì ở cuối?
A. Không có gì  B. Ký tự xuống dòng (`"\r\n"` hoặc `"\n"`)

**Câu 3.** `"\r\n".trim().parse::<u32>()` cho kết quả gì?
A. `Ok(0)`  B. `Err(Empty)`

**Câu 4.** `parse_string_as_u32("0")` (hàm nhận `String`) có compile không?
A. Có  B. Không: `E0308 expected String, found &str`

**Câu 5.** Lệnh nào chạy **tất cả** test, kể cả test `#[ignore]`?
A. `cargo test --ignored`  B. `cargo test -- --ignored`  C. `cargo test -- --include-ignored`

**Câu 6.** `use std::io;` dùng để làm gì?
A. Cài thư viện io  B. Đưa module `io` vào scope để viết gọn `io::stdin()`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **A** | Mỗi hàm một trách nhiệm, nên phần xử lý test được |
| 2 | **B** | Vì vậy phải `trim()` trước khi `parse()` |
| 3 | **B** | Chuỗi rỗng sau khi trim (đã chạy thử) |
| 4 | **B** | Phải `"0".to_string()` |
| 5 | **C** | `-- --ignored` chỉ chạy test bị ignore |
| 6 | **B** | `std` có sẵn, không cần cài |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Separation of concerns | Tách I/O khỏi logic → logic test được bằng dữ liệu giả |
| Đọc input | `String::new()` → `io::stdin().read_line(&mut s)` → `.expect()` → `.trim().parse()` → `.expect()` |
| `use std::io;` | Đưa module vào scope (≈ `#include`) |
| 7 test cho parse | 0 · số dương · âm · thập phân · ký tự · rỗng · > `u32::MAX` |
| `String` vs `&str` | `"..."` là `&str` → `.to_string()` để thành `String` |
| `#[ignore]` | `cargo test` bỏ qua · `-- --ignored` chỉ chạy nó · `-- --include-ignored` chạy tất cả |

> 🔑 **Ý quan trọng nhất:** thứ khó test (bàn phím, UART, cảm biến) thì **giữ thật mỏng**. Thứ cần test (parse, tính toán) thì **tách ra hàm thuần** và test kỹ mọi đầu vào lỗi.

---

## 🏁 Tổng kết Section 5: Unit testing

| Chủ đề | Nhớ gì |
|---|---|
| Framework | Có sẵn, chạy `cargo test`, không cài gì |
| Loại test | Unit (từng hàm, cùng file) · Integration (`tests/`) · Doc test (`///`) · mocking dùng crate ngoài |
| TDD / TLD | 🔴 test fail → 🟢 code vừa đủ → 🔵 refactor · TLD: code trước, test sau · thực tế hay kết hợp |
| Cấu trúc | `#[cfg(test)] mod tests { use super::*; #[test] fn ...() { ... } }` · module con theo hàm · helper không có `#[test]` |
| Assert | `assert!` / `assert_eq!` / `assert_ne!` (luôn có) · `debug_assert!` (chỉ bản debug) |
| Test panic | `#[should_panic]`, `#[should_panic(expected = "chuỗi con")]` |
| Bỏ qua | `#[ignore]` · `cargo test -- --ignored` / `-- --include-ignored` |
| Đường dẫn | `super::` · `super::super::` · `crate::` · `use ...;` |
| Thiết kế | **Tách logic khỏi I/O và phần cứng** → test trên PC. Lỗi kiểu thì compiler đã chặn, không cần test |
