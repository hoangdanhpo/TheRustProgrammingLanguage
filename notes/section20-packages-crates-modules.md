# Section 20: Structuring code: Packages, Crates and Modules

> Tên section tạm đặt theo slide `rust-part-3.pdf` ("Structuring Code in Rust: Crates, Modules, Packages, Editions, and Versioning"). Nếu tên trên Udemy khác, chỉ cần sửa tiêu đề.

| # | Bài | Ghi chú | Code |
|---|---|---|---|
| 158 | Packages and Crates | [Bài 158](#bài-158-packages-and-crates) | [s20_158_package_layout](../projects/s20_158_package_layout/src/main.rs) |
| 159 | [package] section of cargo.toml, Semantic Versioning | [Bài 159](#bài-159-package-section-of-cargotoml-semantic-versioning) | [s20_159_semver](../projects/s20_159_semver/src/main.rs) |
| 160 | Package structuring rules | [Bài 160](#bài-160-package-structuring-rules) | [s20_160_weather_report](../projects/s20_160_weather_report/src/main.rs) |
| 161 | [dependencies] section of cargo.toml | [Bài 161](#bài-161-dependencies-section-of-cargotoml) | [s20_161_features](../projects/s20_161_features/src/main.rs) |
| 162 | Rust editions | [Bài 162](#bài-162-rust-editions) | [s20_162_editions](../projects/s20_162_editions/src/main.rs) |
| 163 | Modules | [Bài 163](#bài-163-modules) | [s20_163_modules](../projects/s20_163_modules/src/main.rs) |
| 164 | Privacy rules summary | [Bài 164](#bài-164-privacy-rules-summary) | [s20_164_privacy](../projects/s20_164_privacy/src/main.rs) |
| 165 | Struct encapsulation | [Bài 165](#bài-165-struct-encapsulation) | [s20_165_struct_encapsulation](../projects/s20_165_struct_encapsulation/src/main.rs) |
| 166 | Organizing modules into separate files | [Bài 166](#bài-166-organizing-modules-into-separate-files) | [s20_166_shapes_files](../projects/s20_166_shapes_files/src/main.rs) |
| 167 | Re-exporting | [Bài 167](#bài-167-re-exporting) | [s20_167_reexport](../projects/s20_167_reexport/src/main.rs) |

➡️ [Tổng kết Section 20](#-tổng-kết-section-20-packages-crates-and-modules)

---

## Bài 158: Packages and Crates

> Slide: `rust-part-3.pdf` trang 1–21.

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Phân biệt **package**, **crate** (binary / library), và **workspace**
- Hiểu `Cargo.toml` (bản thiết kế) và `Cargo.lock` (ảnh chụp phiên bản)
- Tổ chức một package có `lib.rs` + `main.rs` + nhiều binary trong `src/bin/`
- Biết repo học tập này là một **workspace** thật, và cách áp dụng cho firmware

### 1. Ba khái niệm, từ lớn tới nhỏ
```
Workspace (tùy chọn)  ── nhiều package dùng chung 1 Cargo.lock + 1 thư mục target/
  └── Package         ── 1 Cargo.toml · chứa ≥ 1 crate
        └── Crate     ── ĐƠN VỊ BIÊN DỊCH: 1 file gốc → 1 file kết quả
              ├── binary crate   (gốc: main.rs / src/bin/*.rs) → file chạy (.exe)
              └── library crate  (gốc: lib.rs)                  → thư viện (.rlib)
```
| Khái niệm | Là gì | Xác định bởi |
|---|---|---|
| **Package** | Tập hợp ≥ 1 crate được đóng gói cùng nhau | File **`Cargo.toml`** |
| **Crate** | Đơn vị mà `rustc` biên dịch **một lần**: từ 1 file gốc (crate root) ra 1 binary hoặc 1 thư viện | File gốc `main.rs` / `lib.rs` / `src/bin/x.rs` |
| **Workspace** | Nhiều package quản lý chung | `[workspace]` trong `Cargo.toml` ở thư mục gốc |

### 2. `cargo new`: tạo package
Chạy thử trong một thư mục **ngoài** workspace:
```
$ cargo new my_another_rust_project
    Creating binary (application) `my_another_rust_project` package
$ cargo new --lib my_lib
    Creating library `my_lib` package
```
```
my_another_rust_project/          my_lib/
├── Cargo.toml                    ├── Cargo.toml
└── src/                          └── src/
    └── main.rs                       └── lib.rs   ← có sẵn hàm add() + 1 test mẫu
```
`Cargo.toml` được sinh ra:
```toml
[package]
name = "my_another_rust_project"   # tên package
version = "0.1.0"                  # phiên bản CỦA PROJECT (không phải của compiler)
edition = "2024"                   # bài giảng là 2021; cargo hiện tại mặc định 2024

[dependencies]                     # các package khác cần dùng (đang trống)
```
**Edition** là "phiên bản ngôn ngữ" (2015, 2018, 2021, 2024): mỗi edition có thể đổi một ít cú pháp hoặc quy tắc, ví dụ edition 2024 bắt buộc `unsafe extern`. Các crate khác edition **vẫn dùng chung được** trong một project. Toàn bộ repo này dùng 2024.

`version = "0.1.0"` theo **SemVer** (`MAJOR.MINOR.PATCH`): `0.x` nghĩa là đang phát triển, API có thể thay đổi.

### 3. ⭐ `Cargo.toml` vs `Cargo.lock`
| | `Cargo.toml` | `Cargo.lock` |
|---|---|---|
| Ví như | **Bản thiết kế**: "tôi cần gì" | **Ảnh chụp**: "đã dùng chính xác phiên bản nào" |
| Ai viết | Bạn | **Cargo tự sinh**, không sửa tay |
| Ghi phiên bản | Khoảng: `serde = "1.0"` (≥1.0.0, <2.0.0) | Chính xác: `1.0.219` + checksum, **kể cả dependency gián tiếp** |
| Mục đích | Khai báo | **Build tái lập được** (reproducible): máy nào build cũng ra cùng phiên bản |

> 📝 **Kiểm chứng (khác bài giảng):** giảng viên nói `Cargo.lock` không được tạo khi không có dependency. Chạy thử với cargo hiện tại thì **có tạo**: ngay sau `cargo new` chưa có file, nhưng chạy `cargo build` lần đầu thì có `Cargo.lock` chỉ chứa chính package đó:
> ```
> # This file is automatically @generated by Cargo.
> # It is not intended for manual editing.
> version = 4
>
> [[package]]
> name = "my_another_rust_project"
> version = "0.1.0"
> ```

**Có nên commit `Cargo.lock` lên git?**
- **Ứng dụng, firmware**: **có**, để build lại sau 2 năm vẫn ra đúng binary đó.
- Thư viện publish lên crates.io: tùy (hướng dẫn hiện nay cũng khuyên commit).

### 4. Binary crate vs Library crate
| | Binary crate | Library crate |
|---|---|---|
| Gốc | `src/main.rs` (mặc định), `src/bin/*.rs` | `src/lib.rs` |
| Có `fn main`? | **Có**: điểm bắt đầu chương trình | **Không** |
| Kết quả build | File chạy (`.exe`) | Thư viện (`.rlib`) |
| Dùng để | Ứng dụng CLI, firmware... | Chia sẻ code (hàm, struct, enum, trait), làm **dependency** cho crate khác |
| Số lượng / package | **Nhiều** | **0 hoặc 1** |

**Quy tắc package** (slide 17–18):
- Package phải có **ít nhất 1** crate.
- Nhiều binary crate, nhưng **tối đa 1** library crate.
- Chỉ có `src/lib.rs` → 1 lib, 0 binary. Chỉ có `src/main.rs` → 1 binary, 0 lib. Có cả hai → 1 lib + 1 binary, **cùng tên** với package.
- Mỗi file trong **`src/bin/`** là **một binary crate riêng**, có `main` riêng, chạy bằng `cargo run --bin <tên_file>`.

### 5. ⭐ Ví dụ thật: package có 1 lib + 3 binary
Theo slide 19 (`weather_alert`), áp dụng cho bối cảnh embedded:
```
projects/s20_158_package_layout/
├── Cargo.toml
└── src/
    ├── lib.rs              ← library crate: sensor_to_mv(), calibrate(), hằng số
    ├── main.rs             ← binary "s20_158_package_layout" (ứng dụng chính)
    └── bin/
        ├── calibrate.rs    ← binary "calibrate" (công cụ hiệu chuẩn)
        └── report.rs       ← binary "report" (báo cáo log)
```
Các binary dùng lại code của lib **bằng tên package** (dấu `-` trong tên package thành `_`):
```rust
use s20_158_package_layout::{VREF_MV, sensor_to_mv};
```

**Package có nhiều binary thì `cargo run` không biết chạy cái nào** (đã chạy thử, kể cả khi có `main.rs`):
```
error: `cargo run` could not determine which binary to run. Use the `--bin` option to specify a binary,
       or the `default-run` manifest key.
available binaries: my_another_rust_project, srcbin
```
Cách sửa: chạy `--bin <tên>`, hoặc khai báo binary mặc định trong `Cargo.toml`:
```toml
[package]
default-run = "s20_158_package_layout"
```

> ⚠️ **Slide trang 2 vẽ thư mục `bin/` nằm ngoài `src/`.** Chạy thử: Cargo **chỉ tự nhận `src/bin/`**. File trong `bin/` ở gốc package bị bỏ qua (`error: no bin target named 'rootbin'`). Slide 19–21 thì vẽ đúng `src/bin/`.

**File kết quả** trong `target/debug/` (đã build):
```
calibrate.d
calibrate.exe
libs20_158_package_layout.d
libs20_158_package_layout.rlib
report.d
report.exe
s20_158_package_layout.d
s20_158_package_layout.exe
```
3 file `.exe` (3 binary crate) và 1 file `.rlib` (library crate, tên có tiền tố `lib`).

### 6. 🆚 So với C
| C (Makefile / CMake) | Rust (Cargo) |
|---|---|
| `main.c` → `app.exe` | `src/main.rs` → binary crate |
| `foo.c` → `libfoo.a` (static lib) | `src/lib.rs` → `.rlib` (library crate) |
| Nhiều target exe trong một Makefile | `src/bin/*.rs` |
| `Makefile` + tự quản lý thư viện ngoài | **`Cargo.toml`**: build + khai báo dependency |
| Submodule git ghim commit / thư viện vendor | **`Cargo.lock`**: ghim chính xác phiên bản, tự động |
| `#include "foo.h"` + link `-lfoo` | `use ten_package::ham;` (không cần header, không cần cấu hình linker) |

### 7. ⭐ Workspace: chính repo này là ví dụ
`Cargo.toml` ở thư mục gốc repo:
```toml
[workspace]
resolver = "3"
members = ["projects/*", "exercises/*"]   # mỗi bài học là một package
```
```
TheRustProgrammingLanguage/        ← WORKSPACE
├── Cargo.toml                     ← [workspace]: KHÔNG phải package, chỉ liệt kê members
├── Cargo.lock                     ← 1 file lock DUY NHẤT cho mọi package
├── rust-toolchain.toml            ← ghim toolchain: stable + rustfmt + clippy + rust-src
├── target/                        ← 1 thư mục build DÙNG CHUNG
├── projects/
│   ├── s20_158_package_layout/    ← package (Cargo.toml riêng, không có Cargo.lock riêng)
│   └── ...
└── exercises/
    └── ...
```
Hiện tại `Cargo.lock` ở gốc ghi **145 package**, và **không** package con nào có `Cargo.lock` riêng. Vì vậy mọi lệnh trong khóa đều có `-p <tên_package>`:
```sh
cargo run -q -p s20_158_package_layout --bin calibrate
```

> 💡 **Embedded: workspace cho một dự án firmware**
> ```
> firmware-ws/
> ├── Cargo.toml          [workspace] members = ["drivers", "app-fw", "tools"]
> ├── Cargo.lock          ← COMMIT: build firmware tái lập được
> ├── drivers/            ← LIBRARY crate: driver cảm biến, parser giao thức (#![no_std], test trên PC)
> ├── app-fw/             ← BINARY crate: firmware cho MCU (target thumbv7em-none-eabihf)
> └── tools/              ← BINARY crate chạy trên PC: flash, đọc log, hiệu chuẩn (src/bin/*.rs)
> ```
> Logic nằm trong **lib** nên vừa chạy trên MCU, vừa `cargo test` được trên PC (Section 5). Đây chính là mô hình `lib.rs` + `main.rs` + `src/bin/` của bài này, mở rộng lên mức workspace.

### 8. 💻 Code đầy đủ
**`Cargo.toml`:**
```toml
[package]
name = "s20_158_package_layout"
version = "0.1.0"
edition = "2024"
# Package có 3 binary (main.rs + src/bin/*.rs) → không có dòng này thì `cargo run`
# báo lỗi "could not determine which binary to run"
default-run = "s20_158_package_layout"

[dependencies]
```
**`src/lib.rs`:**
```rust
//! Library crate của package `s20_158_package_layout`.
//! Gốc (root) của library crate là file này: src/lib.rs.
//! Mọi binary trong cùng package (main.rs, src/bin/*.rs) dùng lại được các item `pub` ở đây.

/// Điện áp tham chiếu của ADC (mV)
pub const VREF_MV: u32 = 3300;
/// ADC 12-bit: 0..=4095
pub const ADC_MAX: u32 = 4095;

/// Đổi giá trị ADC thô sang millivolt
pub fn sensor_to_mv(raw: u16) -> u32 {
    u32::from(raw).min(ADC_MAX) * VREF_MV / ADC_MAX
}

/// Áp dụng hiệu chuẩn tuyến tính: mv * gain/1000 + offset
pub fn calibrate(mv: u32, gain_permille: u32, offset_mv: i32) -> i32 {
    (mv * gain_permille / 1000) as i32 + offset_mv
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_scale_is_vref() {
        assert_eq!(VREF_MV, sensor_to_mv(4095));
    }

    #[test]
    fn calibration_applies_gain_and_offset() {
        assert_eq!(1010 - 20, calibrate(1000, 1010, -20));
    }
}
```
**`src/main.rs`:**
```rust
//! Section 20 - Bài 158: Packages and Crates
//! Binary crate MẶC ĐỊNH của package (gốc: src/main.rs) — tên binary = tên package.
//!
//! Chạy: cargo run -q -p s20_158_package_layout
//!       cargo run -q -p s20_158_package_layout --bin calibrate
//!       cargo run -q -p s20_158_package_layout --bin report

// Gọi library crate CÙNG package bằng tên package (dấu `-` sẽ thành `_`)
use s20_158_package_layout::{VREF_MV, sensor_to_mv};

fn main() {
    println!("[main] Ứng dụng chính (src/main.rs)");
    for raw in [0_u16, 2048, 4095] {
        println!(
            "[main] ADC {raw:4} → {:4} mV (Vref = {VREF_MV} mV)",
            sensor_to_mv(raw)
        );
    }
}
```
**`src/bin/calibrate.rs`:**
```rust
//! Binary crate phụ: src/bin/calibrate.rs → binary tên `calibrate`
//! Chạy: cargo run -q -p s20_158_package_layout --bin calibrate

use s20_158_package_layout::{calibrate, sensor_to_mv};

fn main() {
    println!("[calibrate] Công cụ hiệu chuẩn (src/bin/calibrate.rs)");
    let (gain, offset) = (1010, -20); // gain 1.010, offset -20 mV
    for raw in [1000_u16, 2000, 3000] {
        let mv = sensor_to_mv(raw);
        println!(
            "[calibrate] raw {raw} → {mv} mV → sau hiệu chuẩn {} mV",
            calibrate(mv, gain, offset)
        );
    }
}
```
**`src/bin/report.rs`:**
```rust
//! Binary crate phụ: src/bin/report.rs → binary tên `report`
//! Chạy: cargo run -q -p s20_158_package_layout --bin report

use s20_158_package_layout::sensor_to_mv;

fn main() {
    println!("[report] Báo cáo log (src/bin/report.rs)");
    let log = [812_u16, 815, 4095, 790];
    let mv: Vec<u32> = log.iter().map(|&r| sensor_to_mv(r)).collect();
    let max = mv.iter().max().copied().unwrap_or(0);
    let avg = mv.iter().sum::<u32>() / mv.len() as u32;
    println!(
        "[report] {} mẫu · max = {max} mV · avg = {avg} mV",
        mv.len()
    );
}
```

**Output:**
```
$ cargo run -q -p s20_158_package_layout
[main] Ứng dụng chính (src/main.rs)
[main] ADC    0 →    0 mV (Vref = 3300 mV)
[main] ADC 2048 → 1650 mV (Vref = 3300 mV)
[main] ADC 4095 → 3300 mV (Vref = 3300 mV)

$ cargo run -q -p s20_158_package_layout --bin calibrate
[calibrate] Công cụ hiệu chuẩn (src/bin/calibrate.rs)
[calibrate] raw 1000 → 805 mV → sau hiệu chuẩn 793 mV
[calibrate] raw 2000 → 1611 mV → sau hiệu chuẩn 1607 mV
[calibrate] raw 3000 → 2417 mV → sau hiệu chuẩn 2421 mV

$ cargo run -q -p s20_158_package_layout --bin report
[report] Báo cáo log (src/bin/report.rs)
[report] 4 mẫu · max = 3300 mV · avg = 1311 mV
```
**Test** `cargo test -p s20_158_package_layout`: test nằm trong `lib.rs` (2 test pass). Cargo chạy test riêng cho **từng crate** trong package, và các binary không có test thì báo `0 tests`:
```
running 2 tests
test tests::calibration_applies_gain_and_offset ... ok
test tests::full_scale_is_vref ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

### 🏋️ Bài tập
**Bài 1:** thêm binary thứ tư `src/bin/selftest.rs` in `"self-test OK"` và gọi `sensor_to_mv(4095)`. Chạy thế nào?
- **Lời giải:** tạo file với `fn main() { println!("self-test OK: {}", s20_158_package_layout::sensor_to_mv(4095)); }`, rồi chạy `cargo run -q -p s20_158_package_layout --bin selftest`. Không cần sửa `Cargo.toml`, vì Cargo tự nhận mọi file trong `src/bin/`.

**Bài 2:** package chỉ có `src/lib.rs`, chạy `cargo run` thì sao?
- **Lời giải:** báo lỗi vì không có binary target nào để chạy. Library không có `main`; chỉ `cargo build` / `cargo test` được.

### ❓ Quiz
**Câu 1.** Một package có tối đa bao nhiêu library crate?
A. 1  B. Không giới hạn

**Câu 2.** `Cargo.lock` có được tạo khi chưa có dependency nào không (cargo hiện tại)?
A. Không  B. Có, sau lần build đầu tiên

**Câu 3.** Binary `src/bin/report.rs` tên là gì?
A. `bin_report`  B. `report`

**Câu 4.** Package có `main.rs` và `src/bin/a.rs`, chạy `cargo run` không kèm `--bin`?
A. Chạy `main.rs`  B. Lỗi "could not determine which binary to run" (trừ khi có `default-run`)

**Câu 5.** Trong workspace của repo này, có bao nhiêu file `Cargo.lock`?
A. Mỗi package một file  B. Một file ở gốc

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **A** | Nhiều binary, tối đa 1 lib |
| 2 | **B** | Đã kiểm chứng, khác bài giảng |
| 3 | **B** | Tên file |
| 4 | **B** | Đã chạy thử |
| 5 | **B** | Workspace dùng chung lock và `target/` |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Package | Có `Cargo.toml` · ≥ 1 crate · ≤ 1 lib · nhiều bin |
| Crate | Đơn vị biên dịch · gốc `main.rs` (bin) / `lib.rs` (lib) / `src/bin/*.rs` (bin phụ) |
| `Cargo.toml` | Bản thiết kế: name, version (SemVer), edition, dependencies |
| `Cargo.lock` | Ảnh chụp phiên bản chính xác · tự sinh · commit cho app/firmware |
| Nhiều binary | `cargo run --bin x` hoặc `default-run` |
| Workspace | Nhiều package · 1 `Cargo.lock` · 1 `target/` · chạy với `-p` |

> 🔑 **Ý quan trọng nhất:** đặt **logic vào library crate** (`lib.rs`), còn binary chỉ là lớp mỏng gọi vào lib. Nhờ vậy cùng một code dùng được cho ứng dụng chính, công cụ phụ (`src/bin/`), test, và cả firmware.

---

## Bài 159: [package] section of Cargo.toml, Semantic Versioning

> Slide: `rust-part-3.pdf` trang 14–16.

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Đọc hiểu cấu trúc `Cargo.toml`: các **section** `[tên]` chứa cặp **key = value**
- Biết `version` là phiên bản **của package**, không phải của `rustc`
- Dùng **SemVer** `MAJOR.MINOR.PATCH` đúng cách, kể cả quy ước của `0.x`
- Hiểu luật **caret** mà Cargo dùng cho `tokio = "1.35.1"`

### 1. Bối cảnh bài giảng: app NYT top stories
Bài tập của giảng viên lấy tin từ API New York Times, dùng `reqwest`, `serde_json::Value`, `tokio` (`async fn main`) và một API key. `cargo build` lập tức báo lỗi **unresolved import**, vì **chưa khai báo dependency nào**. Bài 161 sẽ sửa lỗi này.
```toml
[package]
name = "nyt_top_stories"
version = "0.1.0"
edition = "2021"

[dependencies]
reqwest = { version = "0.11.23", features = ["json"] }
tokio = { version = "1.35.1", features = ["full"] }
serde_json = "1.0.111"
```
> 📝 Trong repo **không** tạo crate này, vì nó cần tải crate từ mạng và sẽ thay đổi `Cargo.lock` của cả workspace. Bài 159–161 minh họa bằng code **không cần dependency nào**.

### 2. Cấu trúc `Cargo.toml`
- Mỗi **section** viết `[tên]`, bên trong là các cặp `key = value` theo đặc tả của Cargo.
- `[package]`: thông tin về package: `name`, `version`, `authors`, `edition`, `description`, `license`, `default-run`...
- **`version` là phiên bản của project**, không liên quan tới phiên bản `rustc`. Phiên bản compiler do `rust-toolchain.toml` hoặc `rust-version = "1.85"` quyết định.

### 3. ⭐ Semantic Versioning: `MAJOR.MINOR.PATCH`
| Phần | Tăng khi | Ví dụ |
|---|---|---|
| **MAJOR** | Thay đổi **không tương thích**: xóa hoặc đổi tên hàm/struct/enum/trait `pub`, đổi chữ ký, thêm hoặc bớt tham số | `2.1.4` → `3.0.0` |
| **MINOR** | Thêm tính năng **tương thích ngược** | `2.1.4` → `2.2.0` |
| **PATCH** | **Sửa lỗi**, API không đổi | `2.1.4` → `2.1.5` |

- Project mới bắt đầu ở **`0.1.0`**.
- **`0.x.y`** nghĩa là đang phát triển, chưa ổn định: kể cả tăng MINOR hay PATCH cũng **có thể phá code**. Cargo xử lý điều này bằng luật caret đặc biệt (mục 4).

### 4. Luật caret của Cargo (bổ sung, đã kiểm tra bằng code)
Viết `tokio = "1.35.1"` trong `Cargo.toml` nghĩa là **`^1.35.1`**:
| Yêu cầu | Khoảng chấp nhận | Vì sao |
|---|---|---|
| `"1.35.1"` | `>=1.35.1, <2.0.0` | MAJOR ≥ 1: giữ nguyên MAJOR |
| `"0.2.3"` | `>=0.2.3, <0.3.0` | MAJOR = 0: MINOR đóng vai "major" |
| `"0.0.3"` | `>=0.0.3, <0.0.4` | `0.0.x`: chỉ đúng PATCH đó |

Chạy thử:
```
[1] 1.35.1 vs 1.4.0: Greater  (so từng số, KHÔNG so chuỗi: 35 > 4)
[1] parse("1.2") = Err("'1.2': cần dạng MAJOR.MINOR.PATCH")
[1] parse("1.x.0") = Err("'x': invalid digit found in string")
[2] "1.35.1" = >=1.35.1, <2.0.0 → 1.35.0✗  1.35.9✓  1.99.0✓  2.0.0✗
[2] "0.2.3" = >=0.2.3, <0.3.0 → 0.2.3✓  0.2.9✓  0.3.0✗  1.0.0✗
[2] "0.0.3" = >=0.0.3, <0.0.4 → 0.0.3✓  0.0.4✗  0.1.0✗  0.0.2✗
[3] 2.1.4 + Sửa lỗi timeout I2C                                → 2.1.5
[3] 2.1.4 + Thêm hàm spi.transfer_in_place()                   → 2.2.0
[3] 2.1.4 + Đổi uart.write(&[u8]) thành write(&[u8], timeout)  → 3.0.0
```
- So sánh phiên bản theo **từng số**, không so chuỗi: `1.35.1 > 1.4.0` vì 35 > 4.
- **crates.io** là kho package chính thức. `cargo add tokio --features full` thêm dependency vào `Cargo.toml` mà không cần sửa tay.

> 💡 **Embedded:** HAL và driver crate tuân SemVer. Firmware khai báo `stm32f4xx-hal = "0.21"` nghĩa là `>=0.21.0, <0.22.0`: Cargo tự lấy bản sửa lỗi `0.21.x`, nhưng **không** tự nhảy lên `0.22`, vốn có thể đổi API của HAL.

### 5. 💻 Code đầy đủ
📄 [projects/s20_159_semver/src/main.rs](../projects/s20_159_semver/src/main.rs) · chạy: `cargo run -q -p s20_159_semver` · test: `cargo test -p s20_159_semver` (test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s)

```rust
//! Section 20 - Bài 159: [package] section of Cargo.toml, Semantic Versioning
//!
//! Chạy:      cargo run -q -p s20_159_semver
//! Chạy test: cargo test -p s20_159_semver
//!
//! Không dùng dependency nào (không cần mạng): tự viết bộ parse/so sánh SemVer
//! và luật "caret" (^) mà Cargo dùng cho `tokio = "1.35.1"`.

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Version {
    major: u64, // thứ tự field = thứ tự so sánh khi derive(PartialOrd, Ord)
    minor: u64,
    patch: u64,
}

impl Version {
    fn parse(s: &str) -> Result<Self, String> {
        let parts: Vec<&str> = s.trim().split('.').collect();
        if parts.len() != 3 {
            return Err(format!("'{s}': cần dạng MAJOR.MINOR.PATCH"));
        }
        let num = |p: &str| p.parse::<u64>().map_err(|e| format!("'{p}': {e}"));
        Ok(Version {
            major: num(parts[0])?,
            minor: num(parts[1])?,
            patch: num(parts[2])?,
        })
    }

    /// Luật caret của Cargo: "1.35.1" nghĩa là ^1.35.1
    ///   ^1.35.1 → >=1.35.1, <2.0.0   (MAJOR khác 0: giữ MAJOR)
    ///   ^0.2.3  → >=0.2.3,  <0.3.0   (MAJOR = 0: giữ MINOR)
    ///   ^0.0.3  → >=0.0.3,  <0.0.4   (0.0.x: giữ đúng PATCH)
    fn caret_upper_bound(self) -> Version {
        match (self.major, self.minor) {
            (0, 0) => Version {
                patch: self.patch + 1,
                ..self
            },
            (0, m) => Version {
                major: 0,
                minor: m + 1,
                patch: 0,
            },
            (m, _) => Version {
                major: m + 1,
                minor: 0,
                patch: 0,
            },
        }
    }

    fn caret_matches(self, candidate: Version) -> bool {
        candidate >= self && candidate < self.caret_upper_bound()
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// Loại thay đổi API → phải tăng phần nào của version
#[derive(Debug, Clone, Copy)]
enum Change {
    BreakingApi, // đổi/xóa hàm pub, đổi chữ ký...
    NewFeature,  // thêm API, không phá code cũ
    BugFix,      // sửa lỗi, API không đổi
}

fn bump(v: Version, change: Change) -> Version {
    match change {
        Change::BreakingApi => Version {
            major: v.major + 1,
            minor: 0,
            patch: 0,
        },
        Change::NewFeature => Version {
            minor: v.minor + 1,
            patch: 0,
            ..v
        },
        Change::BugFix => Version {
            patch: v.patch + 1,
            ..v
        },
    }
}

fn main() {
    // ── 1. Parse & so sánh ──────────────────────────────────────────
    let a = Version::parse("1.35.1").unwrap();
    let b = Version::parse("1.4.0").unwrap();
    println!(
        "[1] {a} vs {b}: {:?}  (so từng số, KHÔNG so chuỗi: 35 > 4)",
        a.cmp(&b)
    );
    println!("[1] parse(\"1.2\") = {:?}", Version::parse("1.2"));
    println!("[1] parse(\"1.x.0\") = {:?}", Version::parse("1.x.0"));

    // ── 2. Luật caret: phiên bản nào thỏa "x.y.z" trong Cargo.toml ───
    for (req, cands) in [
        ("1.35.1", ["1.35.0", "1.35.9", "1.99.0", "2.0.0"]),
        ("0.2.3", ["0.2.3", "0.2.9", "0.3.0", "1.0.0"]),
        ("0.0.3", ["0.0.3", "0.0.4", "0.1.0", "0.0.2"]),
    ] {
        let r = Version::parse(req).unwrap();
        let ok: Vec<String> = cands
            .iter()
            .map(|c| {
                let v = Version::parse(c).unwrap();
                format!("{c}{}", if r.caret_matches(v) { "✓" } else { "✗" })
            })
            .collect();
        println!(
            "[2] \"{req}\" = >={r}, <{} → {}",
            r.caret_upper_bound(),
            ok.join("  ")
        );
    }

    // ── 3. Embedded: thay đổi HAL nào cần tăng phần nào ───────────────
    let hal = Version::parse("2.1.4").unwrap();
    for (what, change) in [
        ("Sửa lỗi timeout I2C", Change::BugFix),
        ("Thêm hàm spi.transfer_in_place()", Change::NewFeature),
        (
            "Đổi uart.write(&[u8]) thành write(&[u8], timeout)",
            Change::BreakingApi,
        ),
    ] {
        println!("[3] {hal} + {what:<50} → {}", bump(hal, change));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(s: &str) -> Version {
        Version::parse(s).unwrap()
    }

    #[test]
    fn numeric_not_lexical_ordering() {
        assert!(v("1.10.0") > v("1.9.9"));
    }

    #[test]
    fn caret_rules_match_cargo_book() {
        assert!(v("1.35.1").caret_matches(v("1.99.0")));
        assert!(!v("1.35.1").caret_matches(v("2.0.0")));
        assert!(!v("0.2.3").caret_matches(v("0.3.0")));
        assert!(!v("0.0.3").caret_matches(v("0.0.4")));
    }

    #[test]
    fn bumps() {
        assert_eq!(v("3.0.0"), bump(v("2.1.4"), Change::BreakingApi));
        assert_eq!(v("2.2.0"), bump(v("2.1.4"), Change::NewFeature));
        assert_eq!(v("2.1.5"), bump(v("2.1.4"), Change::BugFix));
    }
}
```

### ❓ Quiz
**Câu 1.** Đổi `fn write(&[u8])` thành `fn write(&[u8], timeout)` trong thư viện `2.1.4` thì phiên bản mới là?
A. `2.1.5`  B. `2.2.0`  C. `3.0.0`

**Câu 2.** `serde = "1.0"` chấp nhận `1.9.0` không?
A. Có  B. Không

**Câu 3.** `foo = "0.2.3"` chấp nhận `0.3.0` không?
A. Có  B. Không

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **C** | Đổi chữ ký là breaking change |
| 2 | **A** | `^1.0` = `>=1.0.0, <2.0.0` |
| 3 | **B** | Với `0.x`, MINOR là "major" |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| `[package]` | name, version (của project!), edition, authors... |
| SemVer | MAJOR: phá API · MINOR: thêm · PATCH: sửa lỗi · `0.x`: chưa ổn định |
| Caret | `"1.35.1"` = `<2.0.0` · `"0.2.3"` = `<0.3.0` · `"0.0.3"` = `<0.0.4` |

---

## Bài 160: Package structuring rules

> Slide: `rust-part-3.pdf` trang 17–21.

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Nắm quy tắc số lượng crate trong một package
- Biết **crate root** là gì và cách binary dùng lib
- Đổi tên exe bằng **`[[bin]]`**, chọn binary mặc định bằng `default-run`

### 1. Quy tắc (nhắc lại Bài 158)
| Package có | Crate |
|---|---|
| Chỉ `src/lib.rs` | 1 lib, 0 bin |
| Chỉ `src/main.rs` | 1 bin |
| Cả hai | 1 lib + 1 bin (cùng tên package) |
| Thêm `src/bin/*.rs` | Mỗi file = thêm 1 bin |

Ví dụ `weather_report` của bài giảng: `main.rs`, `bin/alert.rs`, `bin/report.rs`, `lib.rs` (có `get_temperature()`) là **4 crate**. Các file này là **crate root**: compiler bắt đầu biên dịch từ đó.

Binary dùng lib bằng `use weather_report::get_temperature;`, và hàm phải là **`pub`**.

### 2. Nhiều binary: `cargo run` báo lỗi
Chạy thử với package tạm `weather_report` (ngoài workspace):
```
error: `cargo run` could not determine which binary to run. Use the `--bin` option to specify a binary,
       or the `default-run` manifest key.
available binaries: alert, report, weather_report
```

### 3. `[[bin]]`: đổi tên exe
```toml
[package]
default-run = "s20_160_weather_app"

[[bin]]
name = "s20_160_weather_app"
path = "src/main.rs"

[[bin]]
name = "s20_160_report_app"
path = "src/bin/report.rs"

[[bin]]
name = "s20_160_alert"
path = "src/bin/alert.rs"
```
- **`[[bin]]` hai ngoặc** = **mảng các bảng** (array of tables) trong TOML: mỗi khối là một binary.
- Bài giảng viết `[bin]` một ngoặc. Đã chạy thử, đó là **lỗi**:
  ```
  error: invalid type: map, expected a sequence
   --> Cargo.toml:8:1
    |
  8 | [bin]
  ```
- File exe trong `target/debug` sau khi build:
  ```
  s20_160_alert.exe
s20_160_report_app.exe
s20_160_weather_app.exe
  ```

> ⚠️ **Trong workspace:** mọi package **dùng chung `target/`**, nên tên binary phải **khác nhau trong cả workspace**. Bài 158 đã có binary `report`, vì thế ở đây đặt tiền tố `s20_160_`.

### 4. 💻 Code đầy đủ và output
📄 [projects/s20_160_weather_report/](../projects/s20_160_weather_report/src/main.rs)

**`Cargo.toml`:**
```toml
[package]
name = "s20_160_weather_report"
version = "0.1.0"
edition = "2024"
# Nhiều binary → chọn binary chạy khi gõ `cargo run` không có --bin
default-run = "s20_160_weather_app"

[dependencies]

# [[bin]] = MẢNG bảng (array of tables): mỗi khối là MỘT binary.
# Dùng để đổi tên exe / đường dẫn file gốc. (Viết [bin] một ngoặc là sai cú pháp.)
# Tên binary phải duy nhất trong cả workspace (dùng chung target/) → thêm tiền tố s20_160_.
[[bin]]
name = "s20_160_weather_app"
path = "src/main.rs"

[[bin]]
name = "s20_160_report_app"
path = "src/bin/report.rs"

[[bin]]
name = "s20_160_alert"
path = "src/bin/alert.rs"
```
**`src/lib.rs`:**
```rust
//! Library crate của package: hàm dùng chung cho mọi binary.

/// Nhiệt độ giả lập của một thành phố (°C)
pub fn get_temperature(city: &str) -> f32 {
    match city {
        "Hanoi" => 31.5,
        "Da Lat" => 18.0,
        _ => 25.0,
    }
}

/// Ngưỡng cảnh báo nắng nóng
pub const HEAT_ALERT_C: f32 = 30.0;
```
**`src/main.rs`, `src/bin/report.rs`, `src/bin/alert.rs`:**
```rust
//! Section 20 - Bài 160: Package structuring rules
//! Binary chính (src/main.rs) — tên exe đổi thành `s20_160_weather_app` bằng [[bin]]
//!
//! Chạy: cargo run -q -p s20_160_weather_report                       (default-run)
//!       cargo run -q -p s20_160_weather_report --bin s20_160_report_app
//!       cargo run -q -p s20_160_weather_report --bin s20_160_alert

use s20_160_weather_report::get_temperature; // hàm phải là `pub` trong lib.rs

fn main() {
    println!("[weather_app] Hanoi: {} °C", get_temperature("Hanoi"));
}
```
```rust
//! Binary phụ: src/bin/report.rs → tên exe `s20_160_report_app` (đặt trong [[bin]])

use s20_160_weather_report::get_temperature;

fn main() {
    for city in ["Hanoi", "Da Lat", "Hue"] {
        println!("[report_app] {city:<7} {:>5.1} °C", get_temperature(city));
    }
}
```
```rust
//! Binary phụ: src/bin/alert.rs → tên exe `s20_160_alert` (đặt trong [[bin]])

use s20_160_weather_report::{HEAT_ALERT_C, get_temperature};

fn main() {
    let t = get_temperature("Hanoi");
    if t > HEAT_ALERT_C {
        println!("[alert] ⚠ Hanoi {t} °C > {HEAT_ALERT_C} °C: cảnh báo nắng nóng!");
    }
}
```
**Output:**
```
$ cargo run -q -p s20_160_weather_report 
[weather_app] Hanoi: 31.5 °C
$ cargo run -q -p s20_160_weather_report --bin s20_160_report_app
[report_app] Hanoi    31.5 °C
[report_app] Da Lat   18.0 °C
[report_app] Hue      25.0 °C
$ cargo run -q -p s20_160_weather_report --bin s20_160_alert
[alert] ⚠ Hanoi 31.5 °C > 30 °C: cảnh báo nắng nóng!
```

### ❓ Quiz
**Câu 1.** Package có `lib.rs`, `main.rs`, `bin/a.rs`, `bin/b.rs` gồm bao nhiêu crate?
A. 2  B. 4

**Câu 2.** Khai báo binary trong `Cargo.toml` dùng gì?
A. `[bin]`  B. `[[bin]]`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | 1 lib + 3 bin |
| 2 | **B** | Mảng bảng; `[bin]` báo lỗi "expected a sequence" |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Crate root | `lib.rs`, `main.rs`, `src/bin/*.rs` |
| Dùng lib | `use ten_package::item;` · item phải `pub` |
| Nhiều bin | `--bin` hoặc `default-run` |
| `[[bin]]` | Đổi tên / đường dẫn binary · tên duy nhất trong workspace |

---

## Bài 161: [dependencies] section of Cargo.toml

> Slide: `rust-part-3.pdf` trang 22.

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Khai báo dependency, hiểu đúng **version requirement**
- Hiểu **feature** (biên dịch có điều kiện) và vì sao `reqwest` thiếu `.json()`
- Tự định nghĩa feature cho crate của mình

### 1. Dependency là gì
- Dependency là **package khác**, có `Cargo.toml` riêng và **edition riêng** (2015, 2018, 2021...). Các edition khác nhau **dùng chung được**.
- Cargo giải **toàn bộ đồ thị** dependency (kể cả dependency gián tiếp), tải từ crates.io, rồi **ghim phiên bản** vào `Cargo.lock`.

### 2. ⚠️ Version requirement (sửa lại bài giảng)
Giảng viên nói `tokio = "1.35.1"` nghĩa là "≥1.35.1 nhưng trong 1.35.x". Điều này **chưa đúng**. Theo Cargo Book, đó là **caret** `^1.35.1` = **`>=1.35.1, <2.0.0`** (đã kiểm chứng ở Bài 159).
| Viết | Nghĩa |
|---|---|
| `"1.35.1"` = `"^1.35.1"` | `>=1.35.1, <2.0.0` |
| `"~1.35.1"` | `>=1.35.1, <1.36.0` (tilde: đúng như ý giảng viên muốn nói) |
| `"=1.35.1"` | Đúng bản `1.35.1` |
| `"*"` | Bất kỳ |
| `">=1.2, <1.5"` | Khoảng tùy chọn |

Ngoài `[dependencies]` còn có `[dev-dependencies]` (chỉ dùng cho test và ví dụ) và `[build-dependencies]` (cho `build.rs`).

### 3. Feature: vì sao `reqwest` thiếu `.json()`
Bài giảng gặp lỗi `no method named 'json' found for struct 'Response'`, vì method `json()` của `reqwest` nằm sau feature **`json`**, mặc định tắt. Sửa bằng cách bật feature:
```toml
reqwest = { version = "0.11.23", features = ["json"] }
tokio = { version = "1.35.1", features = ["full"] }
```
**Feature** = cờ **biên dịch có điều kiện**: code gắn `#[cfg(feature = "json")]` chỉ được biên dịch khi feature đó bật. Crate nhỏ hơn và build nhanh hơn, vì chỉ lấy phần cần dùng.

### 4. ⭐ Tự định nghĩa feature (không cần mạng)
```toml
[features]
default = []                 # mặc định không bật gì
json = []
verbose = []
all = ["json", "verbose"]    # feature gộp
```
```rust
#[cfg(feature = "json")]
fn to_json(r: &Reading) -> String { ... }

#[cfg(feature = "json")]     println!("json : {}", to_json(&r));
#[cfg(not(feature = "json"))] println!("json : (feature \"json\" đang TẮT)");
cfg!(feature = "verbose")    // macro: trả true/false lúc compile
```
Chạy thử với các tổ hợp feature:
```
$ cargo run -q -p s20_161_features 
text : temp0 = 26.5
json : (feature "json" đang TẮT)
features bật: json=false, verbose=false
$ cargo run -q -p s20_161_features --features json
text : temp0 = 26.5
json : {"sensor":"temp0","value":26.5}
features bật: json=true, verbose=false
$ cargo run -q -p s20_161_features --features "json verbose"
  [verbose] đọc cảm biến temp0
text : temp0 = 26.5
json : {"sensor":"temp0","value":26.5}
features bật: json=true, verbose=true
$ cargo run -q -p s20_161_features --features all
  [verbose] đọc cảm biến temp0
text : temp0 = 26.5
json : {"sensor":"temp0","value":26.5}
features bật: json=true, verbose=true
```
Gọi `to_json(&r)` khi **chưa** bật feature (đã chạy thử):
```
error[E0425]: cannot find function `to_json` in this scope
note: found an item that was configured out
   |
19 | #[cfg(feature = "json")]
   |       ---------------- the item is gated behind the `json` feature
```

🆚 **So với C:** feature ≈ `#ifdef CONFIG_JSON` + `-DCONFIG_JSON` trong Makefile, hay Kconfig của Zephyr/ESP-IDF. Khác ở chỗ feature được **khai báo trong `Cargo.toml`**, bật theo dependency, và Cargo tự gộp feature khi nhiều crate cùng dùng một dependency.

> 💡 **Embedded:** feature dùng **khắp nơi** trong firmware Rust:
> - Chọn chip: `esp-hal = { version = "..", features = ["esp32c3"] }`, `stm32f4xx-hal = { features = ["stm32f411"] }`.
> - Bật log `defmt`, chọn board, bật hoặc tắt driver.

### 5. 💻 Code đầy đủ
📄 [projects/s20_161_features/](../projects/s20_161_features/src/main.rs)

**`Cargo.toml`:**
```toml
[package]
name = "s20_161_features"
version = "0.1.0"
edition = "2024"

[dependencies]

# Feature = cờ biên dịch có điều kiện, bật bằng `--features ...`
[features]
default = []          # mặc định: không bật feature nào
json = []             # bật code xuất JSON
verbose = []          # bật log chi tiết
all = ["json", "verbose"]   # feature gộp: bật "all" = bật cả hai
```
```rust
//! Section 20 - Bài 161: [dependencies] section, features
//!
//! Chạy (không feature):  cargo run -q -p s20_161_features
//! Bật 1 feature:         cargo run -q -p s20_161_features --features json
//! Bật nhiều:             cargo run -q -p s20_161_features --features "json verbose"
//! Feature gộp:           cargo run -q -p s20_161_features --features all

struct Reading {
    sensor: &'static str,
    value: f32,
}

/// Luôn có
fn to_text(r: &Reading) -> String {
    format!("{} = {:.1}", r.sensor, r.value)
}

/// Chỉ được biên dịch khi bật feature "json"
#[cfg(feature = "json")]
fn to_json(r: &Reading) -> String {
    format!(r#"{{"sensor":"{}","value":{:.1}}}"#, r.sensor, r.value)
}

/// Macro log chỉ in khi bật "verbose" — tắt thì code log biến mất khỏi binary
macro_rules! vlog {
    ($($arg:tt)*) => {
        if cfg!(feature = "verbose") {
            println!("  [verbose] {}", format!($($arg)*));
        }
    };
}

fn main() {
    let r = Reading {
        sensor: "temp0",
        value: 26.48,
    };
    vlog!("đọc cảm biến {}", r.sensor);

    println!("text : {}", to_text(&r));

    #[cfg(feature = "json")]
    println!("json : {}", to_json(&r));

    #[cfg(not(feature = "json"))]
    println!("json : (feature \"json\" đang TẮT)");

    // Gọi thẳng to_json(&r) ở đây khi KHÔNG bật feature:
    //     ⛔ error[E0425]: cannot find function `to_json` in this scope
    //        note: found an item that was configured out ... the item is gated behind the `json` feature

    println!(
        "features bật: json={}, verbose={}",
        cfg!(feature = "json"),
        cfg!(feature = "verbose")
    );
}
```

### ❓ Quiz
**Câu 1.** `tokio = "1.35.1"` có chấp nhận `1.40.0` không?
A. Có  B. Không

**Câu 2.** Muốn khóa trong `1.35.x`, viết gì?
A. `"1.35.1"`  B. `"~1.35.1"`

**Câu 3.** Gọi hàm có `#[cfg(feature = "json")]` mà chưa bật feature thì sao?
A. Panic  B. Lỗi compile `E0425`: hàm không tồn tại

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **A** | Caret `<2.0.0` |
| 2 | **B** | Tilde |
| 3 | **B** | Code đã bị loại khỏi quá trình biên dịch |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Dependency | Package khác · edition riêng · đồ thị được giải và ghim vào `Cargo.lock` |
| Version | `"x.y.z"` = `^` · `~` · `=` · `*` |
| Feature | `features = ["json"]` · `[features]` · `#[cfg(feature = "..")]` · `--features` |

---

## Bài 162: Rust editions

> Slide: `rust-part-3.pdf` trang 23–26.

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Hiểu edition là gì và vì sao các crate khác edition vẫn dùng chung được
- Thấy tận mắt `async` thành từ khóa từ 2018, và cách dùng raw identifier `r#async`

### 1. Edition là gì
**Edition** là cơ chế đưa vào các thay đổi **không tương thích ngược** (từ khóa mới, quy tắc mới) mà **không phá code cũ**. Edition là **tùy chọn**: mỗi crate tự khai báo trong `Cargo.toml`.
| Edition | Từ Rust | Ghi chú |
|---|---|---|
| 2015 | 1.0 | |
| 2018 | 1.31 | `async`, `await`, `dyn` thành từ khóa; hệ module mới (không cần `mod.rs`) |
| 2021 | 1.56 | Bài giảng nói đây là bản mới nhất |
| **2024** | **1.85** | **Ổn định từ 1.85; repo này dùng 2024**: `static mut` ref là lỗi, `gen` được dành riêng, phải viết `unsafe extern` |

### 2. Ví dụ: `async`
```rust
fn async() -> u8 { 5 }
fn main() { let async = async(); println!("{}", async); }
```
| `rustc --edition` | Kết quả (đã chạy thử) |
|---|---|
| 2015 | ✅ compile, in `5` |
| 2018 / 2021 | ⛔ `error: expected identifier, found keyword 'async'` |
| 2024 | ⛔ cùng lỗi (và báo thêm `gen` trong danh sách từ khóa được mong đợi) |

**Raw identifier** `r#async` cho phép dùng từ khóa làm tên: `fn r#async()`, `let r#async = 5;`.

### 3. ⭐ Trộn edition: crate 2024 dùng thư viện 2015
Crate `s20_162_editions` (edition 2024) phụ thuộc vào `legacy_2015` (edition 2015, có hàm tên `async`), khai báo qua **path dependency**:
```toml
[dependencies]
legacy_2015 = { path = "legacy_2015" }
```
Trong code 2024 phải gọi `legacy_2015::r#async()`. Gọi `legacy_2015::async()` thì lỗi `expected identifier, found keyword 'async'`. Mỗi crate được biên dịch **theo edition của chính nó**, nên vẫn liên kết với nhau bình thường.

> 📝 Path dependency nằm trong thư mục workspace sẽ **tự động thành member** của workspace.

**Nâng edition:** `cargo fix --edition` tự sửa code cho edition kế tiếp, rồi đổi `edition = ".."` trong `Cargo.toml`.

### 4. 💻 Code đầy đủ
📄 [projects/s20_162_editions/](../projects/s20_162_editions/src/main.rs) · chạy: `cargo run -q -p s20_162_editions`

**`Cargo.toml`** và **`legacy_2015/Cargo.toml`:**
```toml
[package]
name = "s20_162_editions"
version = "0.1.0"
edition = "2024"

[dependencies]
# Path dependency: một package khác nằm ngay trong thư mục này, edition 2015
legacy_2015 = { path = "legacy_2015" }
```
```toml
[package]
name = "legacy_2015"
version = "0.1.0"
edition = "2015"   # edition cũ: `async` chưa là từ khóa

[dependencies]
```
**`legacy_2015/src/lib.rs`:**
```rust
//! Thư viện "cũ" viết theo edition 2015: `async` CHƯA là từ khóa → đặt tên hàm được.

/// Hàm tên `async` — hợp lệ ở edition 2015
pub fn async() -> &'static str {
    "gọi từ thư viện edition 2015"
}

/// Hàm bình thường
pub fn checksum(data: &[u8]) -> u8 {
    data.iter().fold(0u8, |acc, b| acc ^ b)
}
```
**`src/main.rs`:**
```rust
//! Section 20 - Bài 162: Rust editions
//! Crate này: edition 2024 · dependency `legacy_2015`: edition 2015 → vẫn dùng chung được.
//!
//! Chạy: cargo run -q -p s20_162_editions
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // Ở edition 2018+ `async` là từ khóa → gọi hàm tên `async` phải dùng RAW IDENTIFIER r#async
    println!("[1] legacy_2015::r#async() → {}", legacy_2015::r#async());
    // legacy_2015::async();
    //     ⛔ error: expected identifier, found keyword `async`

    println!(
        "[2] legacy_2015::checksum(b\"AT\\r\\n\") = 0x{:02X}",
        legacy_2015::checksum(b"AT\r\n")
    );

    // Raw identifier dùng được cho cả biến
    let r#async = 5;
    println!("[3] let r#async = {}", r#async);
}
```
**Output:**
```
[1] legacy_2015::r#async() → gọi từ thư viện edition 2015
[2] legacy_2015::checksum(b"AT\r\n") = 0x12
[3] let r#async = 5
```

### ❓ Quiz
**Câu 1.** Crate edition 2024 có dùng được thư viện edition 2015 không?
A. Có  B. Không

**Câu 2.** Gọi hàm tên `async` từ code edition 2024 thế nào?
A. `async()`  B. `r#async()`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **A** | Edition áp dụng riêng cho từng crate |
| 2 | **B** | Raw identifier |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| Edition | 2015 / 2018 / 2021 / 2024 · khai báo theo từng crate · trộn được |
| Raw identifier | `r#async` |
| Nâng cấp | `cargo fix --edition` |

---

## Bài 163: Modules

> Slide: `rust-part-3.pdf` trang 27–33.

### 🎯 Mục tiêu
Sau bài này bạn sẽ:
- Hiểu **module tree** của một crate, và `mod` để tạo module
- Dùng đường dẫn tương đối, `crate::` (tuyệt đối) và `super::` (module cha)
- Hiểu `pub` cho struct **và** field, và các lỗi privacy thường gặp

### 1. Module dùng để làm gì
| Lý do | Nghĩa |
|---|---|
| Phân cấp | Tổ chức code thành cây |
| Namespace | `geometry::shapes::circle::area` và `rectangle::area` không đụng nhau |
| Đóng gói | Mặc định **private**, chỉ lộ ra thứ cần thiết |
| Tái sử dụng | Gom code liên quan một chỗ |

Ví dụ trong bài giảng:
```
math_library (crate)
 ├── arithmetic
 └── geometry
      └── shapes
           ├── rectangle ── area()
           └── circle    ── area()      ← hai hàm area khác namespace
```
Mỗi crate có một **module gốc ngầm định** (crate root). Từ khóa `crate` chỉ tới module gốc này.

### 2. Demo: `cars` và `motorcycles`
```rust
mod cars {
    pub struct Car { pub make: String, pub model: String, pub year: u32 }
    pub fn info(c: &Car) { ... }
}
let c = cars::Car { .. };   // đường dẫn TƯƠNG ĐỐI (cars là con của module gốc)
cars::info(&c);
```
Lỗi theo từng bước (đã chạy thử):
| Tình huống | Lỗi |
|---|---|
| `struct Car` chưa có `pub` | ⛔ `error[E0603]: struct 'Car' is private` |
| `pub struct Car` nhưng field private | ⛔ `error[E0451]: field 'make' of struct 'Car' is private` |
| Trong `cars`, gọi `log_vehicle_details(..)` (hàm ở gốc) | ⛔ `error[E0425]: cannot find function 'log_vehicle_details' in this scope` |

**`pub struct` chưa đủ**: muốn tạo struct bằng literal từ bên ngoài thì **từng field** cũng phải `pub`.

Gọi hàm ở gốc crate từ trong module:
```rust
crate::log_vehicle_details(&c.make, &c.model, c.year);   // tuyệt đối
// hoặc ở đầu module:
use crate::log_vehicle_details;
```
(Giảng viên quên dấu `&` khi truyền `String` cho tham số `&str`.)

### 3. `super` và quan hệ cha con
```rust
mod parent {
    fn parent_private_function() { .. }
    pub fn call_child() {
        child::child_public_function();
        // child::child_private_function();  ⛔ error[E0603]: function `child_private_function` is private
    }
    pub mod child {
        fn child_private_function() { .. }
        pub fn child_public_function() {
            super::parent_private_function();   // ✅ con gọi private của CHA
        }
    }
}
parent::child::child_public_function();   // main gọi qua đường dẫn đầy đủ
```
`super` = module cha (Bài 25 đã dùng `super::super::` trong test).

### 4. 🆚 So với C
| C | Rust |
|---|---|
| Không có namespace: phải tự đặt tiền tố `uart_init`, `spi_init` | `uart::init`, `spi::init` |
| `static` = chỉ thấy trong file `.c` | Mặc định private trong module |
| Struct trong `.h` thì field luôn lộ ra (trừ opaque pointer) | Field private theo từng field |

### 5. 💻 Code đầy đủ
📄 [projects/s20_163_modules/src/main.rs](../projects/s20_163_modules/src/main.rs) · chạy: `cargo run -q -p s20_163_modules`

```rust
//! Section 20 - Bài 163: Modules
//! Chạy: cargo run -q -p s20_163_modules
//!
//! Cây module của crate này:
//!   crate (gốc ngầm định = main.rs)
//!    ├── log_vehicle_details()
//!    ├── mod cars        { pub struct Car, pub fn info }
//!    ├── mod motorcycles { pub struct Motorcycle, pub fn info }
//!    └── mod parent      { fn parent_private_function, pub mod child { .. } }
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

/// Hàm ở GỐC crate
fn log_vehicle_details(make: &str, model: &str, year: u32) {
    println!("    [log] {make} {model} ({year})");
}

mod cars {
    // struct pub NHƯNG field cũng phải pub thì code bên ngoài mới tạo được bằng literal
    pub struct Car {
        pub make: String,
        pub model: String,
        pub year: u32,
    }
    // (không pub struct) cars::Car { .. }
    //     ⛔ error[E0603]: struct `Car` is private
    // (pub struct, field private) cars::Car { make: .., .. }
    //     ⛔ error[E0451]: field `make` of struct `Car` is private

    pub fn info(c: &Car) {
        println!("[car] {} {} ({})", c.make, c.model, c.year);
        // log_vehicle_details(&c.make, &c.model, c.year);
        //     ⛔ error[E0425]: cannot find function `log_vehicle_details` in this scope
        crate::log_vehicle_details(&c.make, &c.model, c.year); // đường dẫn tuyệt đối từ gốc crate
    }
}

mod motorcycles {
    use crate::log_vehicle_details; // hoặc đưa vào scope một lần bằng `use`

    pub struct Motorcycle {
        pub make: String,
        pub model: String,
        pub year: u32,
    }

    pub fn info(m: &Motorcycle) {
        println!("[motorcycle] {} {} ({})", m.make, m.model, m.year);
        log_vehicle_details(&m.make, &m.model, m.year);
    }
}

mod parent {
    fn parent_private_function() {
        println!("[parent] parent_private_function (private)");
    }

    pub fn call_child() {
        child::child_public_function();
        // child::child_private_function();
        //     ⛔ error[E0603]: function `child_private_function` is private
    }

    pub mod child {
        fn child_private_function() {
            println!("[child]  child_private_function (private)");
        }

        pub fn child_public_function() {
            println!("[child]  child_public_function");
            super::parent_private_function(); // CON gọi được hàm private của CHA
            child_private_function();
        }
    }
}

fn main() {
    let c = cars::Car {
        make: "Toyota".to_string(),
        model: "Vios".to_string(),
        year: 2020,
    };
    cars::info(&c); // đường dẫn tương đối: cars là con của module gốc

    let m = motorcycles::Motorcycle {
        make: "Honda".to_string(),
        model: "Wave".to_string(),
        year: 2018,
    };
    motorcycles::info(&m);

    println!("--- main gọi parent::child::child_public_function()");
    parent::child::child_public_function();
    println!("--- main gọi parent::call_child()");
    parent::call_child();
}
```
**Output:**
```
[car] Toyota Vios (2020)
    [log] Toyota Vios (2020)
[motorcycle] Honda Wave (2018)
    [log] Honda Wave (2018)
--- main gọi parent::child::child_public_function()
[child]  child_public_function
[parent] parent_private_function (private)
[child]  child_private_function (private)
--- main gọi parent::call_child()
[child]  child_public_function
[parent] parent_private_function (private)
[child]  child_private_function (private)
```

### ❓ Quiz
**Câu 1.** `pub struct Car { make: String }`: bên ngoài viết `Car { make: .. }` được không?
A. Được  B. Không: `E0451`, field private

**Câu 2.** Gọi hàm ở gốc crate từ module con?
A. `crate::f()`  B. `root::f()`

**Câu 3.** Module cha gọi hàm private của module con được không?
A. Được  B. Không: `E0603`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Field cũng cần `pub` |
| 2 | **A** | `crate` = gốc |
| 3 | **B** | Private chỉ mở cho chính module đó và các module con của nó |

### 📌 Tóm tắt
| Chủ đề | Nhớ gì |
|---|---|
| `mod` | Tạo module (inline hoặc file) · cây module, gốc = crate |
| Đường dẫn | Tương đối `a::b` · tuyệt đối `crate::a` · cha `super::` · `use` để rút gọn |
| `pub` | Struct **và** field · hàm · module |

---

## Bài 164: Privacy rules summary

> Slide: `rust-part-3.pdf` trang 34.

### 🎯 Mục tiêu
- Nắm 4 quy tắc privacy, và dùng thêm `pub(crate)` / `pub(super)`

### 1. Bốn quy tắc
| # | Quy tắc | Ví dụ (đã chạy thử) |
|---|---|---|
| 1 | Mọi item **mặc định private** | `firmware::firmware_secret()` từ main → ⛔ `E0603: function 'firmware_secret' is private` |
| 2 | **Cha KHÔNG** thấy private của **con** | `firmware` gọi `uart::uart_internal()` → ⛔ `E0603` |
| 3 | **Con THẤY** private của **mọi tổ tiên** | `uart::send` gọi `super::firmware_secret()` ✅ |
| 4 | **Anh em KHÔNG** thấy private của nhau | `spi` gọi `super::uart::uart_internal()` → ⛔ `E0603: function 'uart_internal' is private` |

Muốn chia sẻ giữa anh em: đặt item ở **tổ tiên chung**, hoặc đánh dấu `pub`.

```
crate
 └── firmware                ← firmware_secret() (private)
      ├── uart  ──┐          ← uart_internal() (private), send(), pub(super) baud(), pub(crate) stats()
      │           │  ✗ anh em không thấy private của nhau
      └── spi   ──┘
      con ──▲ thấy private của cha/ông   ·   cha ──✗──▼ không thấy private của con
```

### 2. Mức hiển thị chi tiết (bổ sung)
| Từ khóa | Ai thấy |
|---|---|
| (không có) | Module hiện tại và các module con |
| `pub(super)` | Thêm module **cha**. `firmware::report()` gọi `uart::baud()` ✅, còn main gọi thì ⛔ `E0603: function 'baud' is private` |
| `pub(in crate::a)` | Trong module `crate::a` |
| `pub(crate)` | **Toàn crate**, nhưng crate khác thì không |
| `pub` | Mọi nơi |

> 💡 **Embedded:** driver đặt hàm đọc/ghi thanh ghi thô ở mức private hoặc `pub(crate)`, chỉ lộ API an toàn bằng `pub`. Người dùng thư viện không thể chọc thẳng vào thanh ghi.

### 3. 💻 Code đầy đủ
📄 [projects/s20_164_privacy/src/main.rs](../projects/s20_164_privacy/src/main.rs) · chạy: `cargo run -q -p s20_164_privacy`

```rust
//! Section 20 - Bài 164: Privacy rules summary
//! Chạy: cargo run -q -p s20_164_privacy
//!
//!   crate
//!    └── mod firmware
//!         ├── fn firmware_secret()            (private)
//!         ├── mod uart  { fn uart_internal(), pub fn send(), pub(super) fn baud(), pub(crate) fn stats() }
//!         └── mod spi   { pub fn transfer() }
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

mod firmware {
    fn firmware_secret() -> u32 {
        0xC0FFEE
    }

    pub mod uart {
        fn uart_internal() -> &'static str {
            "uart_internal"
        }

        pub fn send(b: u8) {
            // Quy tắc 3: CON truy cập được private của MỌI tổ tiên
            let key = super::firmware_secret();
            println!("[uart] send 0x{b:02X} ({}, key 0x{key:X})", uart_internal());
        }

        /// pub(super): chỉ module cha (firmware) thấy
        pub(super) fn baud() -> u32 {
            115_200
        }

        /// pub(crate): mọi nơi trong crate thấy, nhưng crate khác thì không
        pub(crate) fn stats() -> u32 {
            42
        }
    }

    pub mod spi {
        pub fn transfer(b: u8) -> u8 {
            // Quy tắc 4: anh em KHÔNG truy cập private của nhau
            // super::uart::uart_internal();
            //     ⛔ error[E0603]: function `uart_internal` is private
            println!("[spi]  transfer 0x{b:02X}");
            !b
        }
    }

    pub fn report() {
        // Quy tắc 2: CHA không truy cập private của CON
        // uart::uart_internal();
        //     ⛔ error[E0603]: function `uart_internal` is private
        println!("[firmware] baud (pub(super)) = {}", uart::baud());
    }
}

fn main() {
    // Quy tắc 1: mặc định private → chỉ dùng được item pub
    firmware::uart::send(0x41);
    let r = firmware::spi::transfer(0x0F);
    println!("[main] spi trả về 0x{r:02X}");
    firmware::report();
    println!("[main] stats (pub(crate)) = {}", firmware::uart::stats());
    // firmware::uart::baud();
    //     ⛔ error[E0603]: function `baud` is private   (pub(super) chỉ cho firmware)
    // firmware::firmware_secret();
    //     ⛔ error[E0603]: function `firmware_secret` is private
}
```
**Output:**
```
[uart] send 0x41 (uart_internal, key 0xC0FFEE)
[spi]  transfer 0x0F
[main] spi trả về 0xF0
[firmware] baud (pub(super)) = 115200
[main] stats (pub(crate)) = 42
```

### ❓ Quiz
**Câu 1.** Module `uart` gọi được hàm private của module `spi` (anh em) không?
A. Được  B. Không

**Câu 2.** Hàm chỉ cần dùng trong crate, không lộ ra cho crate khác, thì đánh dấu gì?
A. `pub`  B. `pub(crate)`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | Quy tắc 4 |
| 2 | **B** | |

---

## Bài 165: Struct encapsulation

### 🎯 Mục tiêu
- Áp dụng mẫu **struct `pub`, field private, method `pub`**: constructor, getter, setter có kiểm tra

### 1. Vì sao không để field `pub`
Field `pub` thì code bên ngoài gán được **giá trị sai** (`year = 9999`, `duty = 150%`). Đóng gói giúp dữ liệu **luôn hợp lệ**: chỉ có một cửa vào, là method có kiểm tra.

```rust
pub struct Car { make: String, model: String, year: u32 }   // field private
impl Car {                                                  // impl KHÔNG cần pub
    pub fn new(make: &str, model: &str, year: u32) -> Self { .. }
    pub fn make(&self) -> &str { &self.make }               // getter
    pub fn set_year(&mut self, year: u32) {                 // setter có kiểm tra
        if (1886..=2030).contains(&year) { self.year = year; }
    }
}
```
Truy cập field từ ngoài module (đã chạy thử):
```
error[E0616]: field `year` of struct `Car` is private
```

### 2. Embedded: setter trả `Result`
```rust
pub fn set_duty(&mut self, pct: u8) -> Result<(), PwmError> {
    if pct > 100 { return Err(PwmError::DutyOver100(pct)); }
    self.duty_percent = pct;
    Ok(())
}
```
`Pwm::new(500_000)` trả `Err(FreqOutOfRange(500000))`, nên **không thể** tạo một `Pwm` cấu hình sai.

🆚 **So với C:** muốn giấu field trong C phải dùng **opaque pointer** (`typedef struct pwm pwm_t;` trong `.h`, định nghĩa struct trong `.c`), kèm `malloc` hoặc pool tĩnh. Rust giấu field **mà không cần con trỏ hay heap**.

### 3. Tên module: `snake_case`
`mod CarModule {}` → ⚠️ `warning: module 'CarModule' should have a snake case name` (đã chạy thử).

### 4. 💻 Code đầy đủ
📄 [projects/s20_165_struct_encapsulation/src/main.rs](../projects/s20_165_struct_encapsulation/src/main.rs) · chạy: `cargo run -q -p s20_165_struct_encapsulation`

```rust
//! Section 20 - Bài 165: Struct encapsulation
//! Chạy: cargo run -q -p s20_165_struct_encapsulation
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

mod car {
    /// struct PUB, field PRIVATE → bên ngoài chỉ đi qua method
    #[derive(Debug)]
    pub struct Car {
        make: String,
        model: String,
        year: u32,
    }

    // `impl` không cần (và không được) gắn pub; từng method mới cần pub
    impl Car {
        pub fn new(make: &str, model: &str, year: u32) -> Self {
            Car {
                make: make.to_string(),
                model: model.to_string(),
                year,
            }
        }
        // getter: chỉ đọc
        pub fn make(&self) -> &str {
            &self.make
        }
        pub fn model(&self) -> &str {
            &self.model
        }
        pub fn year(&self) -> u32 {
            self.year
        }
        /// setter có KIỂM TRA → dữ liệu luôn hợp lệ
        pub fn set_year(&mut self, year: u32) {
            if (1886..=2030).contains(&year) {
                self.year = year;
            } else {
                println!("    [set_year] bỏ qua năm không hợp lệ: {year}");
            }
        }
    }
}

// ── Embedded: cấu hình PWM, setter trả Result ────────────────────────
mod pwm {
    #[derive(Debug)]
    pub struct Pwm {
        freq_hz: u32,
        duty_percent: u8,
    }

    #[derive(Debug, PartialEq)]
    pub enum PwmError {
        FreqOutOfRange(u32),
        DutyOver100(u8),
    }

    impl Pwm {
        pub fn new(freq_hz: u32) -> Result<Self, PwmError> {
            let mut p = Pwm {
                freq_hz: 1_000,
                duty_percent: 0,
            };
            p.set_freq(freq_hz)?;
            Ok(p)
        }
        pub fn set_freq(&mut self, hz: u32) -> Result<(), PwmError> {
            if !(1..=100_000).contains(&hz) {
                return Err(PwmError::FreqOutOfRange(hz));
            }
            self.freq_hz = hz;
            Ok(())
        }
        pub fn set_duty(&mut self, pct: u8) -> Result<(), PwmError> {
            if pct > 100 {
                return Err(PwmError::DutyOver100(pct));
            }
            self.duty_percent = pct;
            Ok(())
        }
        /// Giá trị ghi vào thanh ghi so sánh (timer ARR = 999)
        pub fn compare_value(&self) -> u32 {
            999 * u32::from(self.duty_percent) / 100
        }
        pub fn freq_hz(&self) -> u32 {
            self.freq_hz
        }
    }
}

// mod CarModule {}
//     ⚠️ warning: module `CarModule` should have a snake case name

fn main() {
    let mut c = car::Car::new("Toyota", "Vios", 2020);
    println!("[1] {} {} ({})", c.make(), c.model(), c.year());
    // println!("{}", c.year);
    //     ⛔ error[E0616]: field `year` of struct `Car` is private
    // c.year = 9999;
    //     ⛔ error[E0616]: field `year` of struct `Car` is private
    c.set_year(2023);
    c.set_year(9999); // bị từ chối
    println!("[1] sau set_year: {c:?}");

    let mut p = pwm::Pwm::new(20_000).expect("20 kHz nằm trong dải hợp lệ");
    println!("[2] set_duty(75)  → {:?}", p.set_duty(75));
    println!("[2] set_duty(150) → {:?}", p.set_duty(150));
    println!("[2] set_freq(0)   → {:?}", p.set_freq(0));
    println!(
        "[2] PWM {} Hz, compare = {} (duty vẫn 75%)",
        p.freq_hz(),
        p.compare_value()
    );
    println!("[2] Pwm::new(500_000) → {:?}", pwm::Pwm::new(500_000));
}
```
**Output:**
```
[1] Toyota Vios (2020)
    [set_year] bỏ qua năm không hợp lệ: 9999
[1] sau set_year: Car { make: "Toyota", model: "Vios", year: 2023 }
[2] set_duty(75)  → Ok(())
[2] set_duty(150) → Err(DutyOver100(150))
[2] set_freq(0)   → Err(FreqOutOfRange(0))
[2] PWM 20000 Hz, compare = 749 (duty vẫn 75%)
[2] Pwm::new(500_000) → Err(FreqOutOfRange(500000))
```

### 🏋️ Bài tập
**Bài 1:** thêm getter `duty(&self) -> u8` cho `Pwm`. Có cần setter `set_compare` không?
- **Lời giải:** `pub fn duty(&self) -> u8 { self.duty_percent }`. **Không** nên có `set_compare`: giá trị compare **suy ra** từ duty, nên cho đặt trực tiếp sẽ làm 2 field không còn khớp nhau. Đó chính là lợi ích của đóng gói.

### ❓ Quiz
**Câu 1.** `impl Car` có cần `pub` không?
A. Có  B. Không, chỉ từng method cần `pub`

**Câu 2.** `c.year = 9999` từ ngoài module khi field private?
A. Gán được  B. Lỗi `E0616`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | |
| 2 | **B** | |

---

## Bài 166: Organizing modules into separate files

> Slide: `rust-part-3.pdf` trang 35–37.

### 🎯 Mục tiêu
- Tách module ra file riêng, theo cả 2 kiểu: `mod.rs` và kiểu mới (Rust 2018+)
- Hiểu `mod x;` là **khai báo**, compiler tự tìm file
- Hiểu privacy của module con và method

### 1. Từng bước như bài giảng
**Bước 1:** chuyển thân `mod circle { ... }` sang file `src/circle.rs`, **không** giữ vỏ `mod circle {}`.

**Bước 2:** khai báo trong `main.rs`:
```rust
mod circle;   // compiler tìm src/circle.rs HOẶC src/circle/mod.rs
mod square;
```
Thiếu khai báo thì lỗi (đã chạy thử): `error[E0433]: cannot find module or crate 'circle' in this scope`.

**Bước 3, kiểu thư mục:** `src/circle/mod.rs`. Tên file **bắt buộc** là `mod.rs`, và code `main.rs` không cần sửa gì.

**Bước 4, module con:** `src/circle/properties.rs`, khai báo `mod properties;` trong `circle/mod.rs`:
```rust
use super::Circle;
impl Circle {
    pub fn circumference(&self) -> f64 { .. }   // main gọi c.circumference() ĐƯỢC
}                                               // dù module properties private: method theo visibility của Circle
pub fn arc_length(radius: f64, angle_rad: f64) -> f64 { radius * angle_rad }
```

**Bước 5:** main gọi `circle::properties::arc_length(..)` khi `properties` còn private (đã chạy thử):
```
error[E0603]: module `properties` is private
```
→ Sửa thành `pub mod properties;`.

> ⚠️ `arc_length` nhận **radian**. Giảng viên truyền 90 (độ), sai! Phải đổi: `90.0_f64.to_radians()`. Chạy thử: đúng = `4.712`, truyền nhầm 90 = `270.000`.

### 2. Hai kiểu bố cục
```
KIỂU mod.rs (bài giảng)            KIỂU MỚI (Rust 2018+, khuyên dùng)
src/                               src/
├── main.rs  (mod circle;)         ├── main.rs  (mod square;)
└── circle/                        ├── square.rs        ← module square
    ├── mod.rs   ← module circle   └── square/
    └── properties.rs                  └── metrics.rs   ← module square::metrics
```
Crate demo dùng **cả hai**: `circle` theo kiểu `mod.rs`, `square` theo kiểu mới.

Có **cả** `circle.rs` lẫn `circle/mod.rs` (đã chạy thử):
```
error[E0761]: file for module `circle` found at both "src\circle.rs" and "src\circle\mod.rs"
  = help: delete or rename one of them to remove the ambiguity
```

```
Cây module:                 = cây file
crate
 ├── circle                   src/circle/mod.rs
 │    └── properties (pub)    src/circle/properties.rs
 └── square                   src/square.rs
      └── metrics (pub)       src/square/metrics.rs
```

🆚 **So với C:**
| C | Rust |
|---|---|
| `circle.h` (khai báo) + `circle.c` (định nghĩa) | Một file `circle.rs`, không cần header |
| `#include "circle.h"` | `mod circle;` (chỉ ở file cha) + `use` |
| `static` trong `.c` = private | Mặc định private |
| Thêm file vào Makefile/CMake | Compiler tự tìm theo `mod` |

### 3. 💻 Code đầy đủ
📄 [projects/s20_166_shapes_files/](../projects/s20_166_shapes_files/src/main.rs) · chạy: `cargo run -q -p s20_166_shapes_files`

**`src/main.rs`:**
```rust
//! Section 20 - Bài 166: Organizing modules into separate files
//! Chạy: cargo run -q -p s20_166_shapes_files
//!
//! Cây module:                     File:
//!   crate (main.rs)                 src/main.rs
//!    ├── circle                     src/circle/mod.rs        (kiểu mod.rs — bài giảng)
//!    │    └── properties (pub)      src/circle/properties.rs
//!    └── square                     src/square.rs            (kiểu mới, Rust 2018+)
//!         └── metrics (pub)         src/square/metrics.rs
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

// Khai báo module: compiler tìm circle.rs HOẶC circle/mod.rs cạnh file này
mod circle;
mod square;
// (thiếu 2 dòng trên) circle::Circle
//     ⛔ error[E0433]: cannot find module or crate `circle` in this scope

use std::f64::consts::PI;

fn main() {
    let c = circle::Circle { radius: 3.0 };
    println!("[1] circle area          = {:.3}", c.area());
    // circumference() định nghĩa trong module PRIVATE? — vẫn gọi được vì Circle là pub
    println!("[1] circle circumference = {:.3}", c.circumference());

    // arc_length nhận RADIAN — bài giảng truyền độ, phải đổi: 90° → π/2
    let angle_deg: f64 = 90.0;
    println!(
        "[2] arc_length(r=3, {angle_deg}°) = {:.3}",
        circle::properties::arc_length(3.0, angle_deg.to_radians())
    );
    // (khi circle/mod.rs ghi `mod properties;` không pub)
    //     ⛔ error[E0603]: module `properties` is private
    println!(
        "[2] (truyền nhầm 90 như là radian: {:.3} — sai!)",
        circle::properties::arc_length(3.0, 90.0)
    );
    println!("[2] kiểm tra: π·r/2 = {:.3}", PI * 3.0 / 2.0);

    let s = square::Square { side: 3.0 };
    println!("[3] square area     = {:.3}", s.area());
    println!("[3] square diagonal = {:.3}", square::metrics::diagonal(&s));
}
```
**`src/circle/mod.rs`:**
```rust
//! Module `circle` — kiểu thư mục: src/circle/mod.rs (tên file BẮT BUỘC là mod.rs)
//! Nội dung = phần thân của `mod circle { ... }` cũ, KHÔNG có vỏ `mod circle {}`.

// Khai báo module con: compiler tìm src/circle/properties.rs
pub mod properties;
// (viết `mod properties;` — không pub) → main gọi circle::properties::arc_length
//     ⛔ error[E0603]: module `properties` is private

pub struct Circle {
    pub radius: f64,
}

impl Circle {
    pub fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius * self.radius
    }
}
```
**`src/circle/properties.rs`:**
```rust
//! Module `circle::properties` — src/circle/properties.rs

use super::Circle; // Circle nằm ở module cha (circle)

// Thêm method cho Circle từ một module KHÁC (cùng crate) — hợp lệ.
// Method này pub → gọi được ở mọi nơi thấy Circle, dù module `properties` có private hay không.
impl Circle {
    pub fn circumference(&self) -> f64 {
        2.0 * std::f64::consts::PI * self.radius
    }
}

/// Độ dài cung: L = r · θ, với θ tính bằng RADIAN
pub fn arc_length(radius: f64, angle_rad: f64) -> f64 {
    radius * angle_rad
}
```
**`src/square.rs`:**
```rust
//! Module `square` — kiểu MỚI (Rust 2018+): src/square.rs + thư mục src/square/ cho module con.
//! Không cần mod.rs; đây là cách được khuyên dùng hiện nay.

pub mod metrics; // compiler tìm src/square/metrics.rs

pub struct Square {
    pub side: f64,
}

impl Square {
    pub fn area(&self) -> f64 {
        self.side * self.side
    }
}
```
**`src/square/metrics.rs`:**
```rust
//! Module `square::metrics` — src/square/metrics.rs

use super::Square;

/// Đường chéo hình vuông: side · √2
pub fn diagonal(s: &Square) -> f64 {
    s.side * std::f64::consts::SQRT_2
}
```
**Output:**
```
[1] circle area          = 28.274
[1] circle circumference = 18.850
[2] arc_length(r=3, 90°) = 4.712
[2] (truyền nhầm 90 như là radian: 270.000 — sai!)
[2] kiểm tra: π·r/2 = 4.712
[3] square area     = 9.000
[3] square diagonal = 4.243
```

### ❓ Quiz
**Câu 1.** `mod circle;` trong `main.rs` thì compiler tìm file nào?
A. `src/circle.rs` hoặc `src/circle/mod.rs`  B. `circle.h`

**Câu 2.** Có cả `circle.rs` lẫn `circle/mod.rs` thì sao?
A. Chọn `circle.rs`  B. Lỗi `E0761`

**Câu 3.** Method `pub` định nghĩa trong module private có gọi được từ main không (struct `pub`)?
A. Có  B. Không

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **A** | |
| 2 | **B** | |
| 3 | **A** | Method theo visibility của chính nó và của kiểu, không theo module chứa impl |

---

## Bài 167: Re-exporting

> Slide: `rust-part-3.pdf` trang 38–40. Sơ đồ cây module ở trang 38–39 vẽ bằng hình khối nên không trích được ảnh; cây bên dưới được dựng lại từ chữ trên slide.

### 🎯 Mục tiêu
- Dùng `pub use` để **đơn giản hóa API** và **giấu cấu trúc bên trong**
- Phân biệt `mod x;` (khai báo) với `pub use x::item;` (re-export)

### 1. Vấn đề
Sau Bài 166, người dùng phải gọi `circle::properties::arc_length(..)`, nghĩa là phải biết bên trong `circle` có module `properties`.

### 2. `pub use`: re-export
Trong `circle/mod.rs`:
```rust
mod properties;                          // KHAI BÁO module con (có thể để private!)
pub use properties::arc_length;          // RE-EXPORT: công khai dưới tên circle::arc_length
pub use properties::sector_area as sector;   // re-export + đổi tên
```
Giờ người dùng gọi `circle::arc_length(..)`, **như thể** hàm nằm ngay trong `circle`.

| Dòng | Ý nghĩa |
|---|---|
| `mod properties;` / `pub mod properties;` | **Khai báo module**: báo compiler biên dịch `properties.rs` như một phần của `circle` |
| `use properties::arc_length;` | Đưa vào scope **nội bộ** của `circle`, không lộ ra ngoài |
| `pub use properties::arc_length;` | Đưa vào scope **và công khai** dưới namespace `circle` |

### 3. ⭐ Giấu cấu trúc bên trong (đã kiểm chứng)
`properties` để **private**, nhưng nhờ re-export, `circle::arc_length` vẫn chạy. Còn đường cũ thì bị chặn:
```
circle::properties::arc_length(..)
error[E0603]: module `properties` is private
```
Sau này có đổi tên hoặc chuyển `properties` đi đâu, chỉ cần sửa dòng `pub use`; code của người dùng không phải sửa gì.

Chỉ dùng `use` (không có `pub`) rồi main gọi `circle::arc_length` (đã chạy thử):
```
error[E0603]: function import `arc_length` is private
note: the function import `arc_length` is defined here...
note: ...and refers to the function `arc_length` which is defined here
```

### 4. Mẫu prelude và facade (bổ sung)
```rust
mod prelude {
    pub use crate::circle::{Circle, arc_length, sector};
}
use prelude::*;            // một dòng là có đủ thứ hay dùng
```
- Thư viện thường re-export ở `lib.rs` gốc, hoặc gom vào module `prelude`.
- Ví dụ trong embedded: `embedded_hal::digital::OutputPin`, các HAL có `use stm32f4xx_hal::prelude::*;`, `esp_hal::prelude::*`. Người dùng không cần biết trait nằm sâu ở module nào.
- `pub use x::*` (glob) re-export tất cả item `pub` của `x`.

🆚 **So với C: umbrella header**:
```c
/* circle.h — header "mặt tiền" */
#include "circle_internal/properties.h"   /* người dùng chỉ #include "circle.h" */
```
Khác ở chỗ C không ẩn được `properties.h`: ai cũng `#include` thẳng được. Rust thì `mod properties;` private là **chặn hẳn**.

### 5. 💻 Code đầy đủ
📄 [projects/s20_167_reexport/](../projects/s20_167_reexport/src/main.rs) · chạy: `cargo run -q -p s20_167_reexport`

**`src/main.rs`:**
```rust
//! Section 20 - Bài 167: Re-exporting (pub use)
//! Chạy: cargo run -q -p s20_167_reexport
//!
//!   crate (main.rs)
//!    ├── circle                (src/circle/mod.rs)
//!    │    ├── properties       (src/circle/properties.rs) — PRIVATE, ẩn khỏi người dùng
//!    │    ├── pub use properties::arc_length;              ← re-export
//!    │    └── pub use properties::sector_area as sector;   ← re-export + đổi tên
//!    └── prelude               (gom các item hay dùng: mẫu "prelude"/facade)
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

mod circle;

/// Mẫu prelude: gom những thứ hay dùng vào một chỗ → người dùng chỉ cần `use prelude::*;`
mod prelude {
    pub use crate::circle::{Circle, arc_length, sector};
}

use prelude::*;

fn main() {
    let c = Circle { radius: 3.0 };
    let angle = 90.0_f64.to_radians();

    // TRƯỚC: circle::properties::arc_length(..) — phải biết cấu trúc bên trong
    // circle::properties::arc_length(2.0, angle);
    //     ⛔ error[E0603]: module `properties` is private   (properties đã được ẩn)

    // SAU: gọi như thể arc_length nằm ngay trong circle
    println!(
        "[1] circle::arc_length(3, 90°) = {:.3}",
        circle::arc_length(c.radius, angle)
    );
    // Qua prelude: không cần tiền tố
    println!(
        "[2] arc_length (prelude)     = {:.3}",
        arc_length(c.radius, angle)
    );
    // Re-export kèm đổi tên: sector_area → sector
    println!(
        "[3] sector (đổi tên)         = {:.3}",
        sector(c.radius, angle)
    );
    println!("[4] area                     = {:.3}", c.area());
}
```
**`src/circle/mod.rs`:**
```rust
//! Module `circle` — mặt tiền (facade) của phần hình tròn.

// Khai báo module con (PRIVATE): compiler biên dịch properties.rs như một phần của circle
mod properties;

// Re-export: đưa vào scope VÀ công khai dưới tên circle::arc_length
pub use properties::arc_length;
// Re-export kèm đổi tên
pub use properties::sector_area as sector;

// Chỉ `use` (không pub) thì KHÔNG re-export:
//   use properties::arc_length;   → main gọi circle::arc_length
//     ⛔ error[E0603]: function import `arc_length` is private

pub struct Circle {
    pub radius: f64,
}

impl Circle {
    pub fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius * self.radius
    }
}
```
**`src/circle/properties.rs`:**
```rust
//! Module `circle::properties` — chi tiết bên trong, người dùng không cần biết

/// Độ dài cung: L = r · θ (θ: radian)
pub fn arc_length(radius: f64, angle_rad: f64) -> f64 {
    radius * angle_rad
}

/// Diện tích hình quạt: A = r² · θ / 2
pub fn sector_area(radius: f64, angle_rad: f64) -> f64 {
    radius * radius * angle_rad / 2.0
}
```
**Output:**
```
[1] circle::arc_length(3, 90°) = 4.712
[2] arc_length (prelude)     = 4.712
[3] sector (đổi tên)         = 7.069
[4] area                     = 28.274
```

### ❓ Quiz
**Câu 1.** Muốn người dùng gọi `circle::arc_length` mà vẫn giấu `properties`?
A. `pub mod properties;`  B. `mod properties;` + `pub use properties::arc_length;`

**Câu 2.** `use properties::arc_length;` (không `pub`) có re-export không?
A. Có  B. Không: `E0603 function import is private`

**Đáp án**
| Câu | Đáp án | Giải thích |
|---|---|---|
| 1 | **B** | |
| 2 | **B** | |

### 📌 Tóm tắt (Bài 163–167)
| Chủ đề | Nhớ gì |
|---|---|
| `mod x;` | Khai báo module, compiler tìm file |
| `use` | Rút gọn đường dẫn trong scope nội bộ |
| `pub use` | Re-export: đưa vào scope **và** công khai · `as` đổi tên · `*` glob |
| Facade / prelude | Giấu cấu trúc bên trong, API ngắn gọn |

---

## 🏁 Tổng kết Section 20: Packages, Crates and Modules

| Chủ đề | Nhớ gì |
|---|---|
| Package / crate | Package = `Cargo.toml` + ≥ 1 crate · crate = đơn vị biên dịch · ≤ 1 lib (`lib.rs`) + nhiều bin (`main.rs`, `src/bin/*.rs`) · `[[bin]]`, `default-run` |
| Workspace | Nhiều package, 1 `Cargo.lock`, 1 `target/` (chính repo này) · tên bin duy nhất |
| `Cargo.toml [package]` | name, version (của project), edition · SemVer MAJOR.MINOR.PATCH · `0.x` chưa ổn định |
| `Cargo.lock` | Ảnh chụp phiên bản chính xác · tự sinh khi build (kể cả khi không có dependency) · commit cho app/firmware |
| `[dependencies]` | `"1.35.1"` = `^` = `<2.0.0` · `~` · `=` · `*` · features `{ version, features = [..] }` · dev/build-dependencies |
| Features | `[features]` · `#[cfg(feature = "..")]` · `--features` · chọn chip/board trong embedded |
| Editions | 2015/2018/2021/2024 · theo từng crate, trộn được · `r#async` · `cargo fix --edition` |
| Module | `mod` (inline / file) · cây module, gốc = `crate` · `super::` · `use` |
| Privacy | Mặc định private · cha không thấy private của con · con thấy private của tổ tiên · anh em không thấy nhau · `pub(crate)`, `pub(super)` |
| Struct encapsulation | Struct `pub`, field private · `new` + getter + setter có kiểm tra (Result) · `impl` không cần pub |
| File | `mod x;` → `x.rs` hoặc `x/mod.rs` (không được có cả hai: `E0761`) · kiểu mới `x.rs` + `x/` |
| Re-export | `pub use a::b;` · giấu module bên trong · prelude / facade |
| Embedded | Workspace: lib driver (`no_std`, test trên PC) + bin firmware + bin công cụ · features cho chip · HAL prelude · API an toàn, thanh ghi thô private |

> 🔑 **Ý quan trọng nhất của Section 20:** Rust dùng **cây module + privacy mặc định** thay cho cặp `.h`/`.c` và `static` của C, còn **Cargo** thay Makefile và quản lý thư viện. Logic đặt trong lib crate, chỉ lộ ra API an toàn bằng `pub` / `pub use`.
