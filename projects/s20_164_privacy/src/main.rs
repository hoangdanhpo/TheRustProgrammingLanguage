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
