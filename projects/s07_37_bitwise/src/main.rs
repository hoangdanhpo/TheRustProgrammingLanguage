//! Section 7 - Bài 37: Bitwise operators
//! Chạy: cargo run -q -p s07_37_bitwise
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

fn main() {
    // ── 1. ! : bitwise NOT (số nguyên) / logical NOT (bool) ─────────
    let x: u8 = 0b0000_0101;
    println!("[1] x  = {x:#010b}");
    println!("[1] !x = {:#010b}  (u8: đảo từng bit)", !x);
    println!("[1] !true = {}       (bool: logical NOT)", !true);
    // let y = ~x;
    //     ⛔ error: `~` cannot be used as a unary operator — help: use `!` to perform bitwise not

    // ── 2. & | ^ : AND, OR, XOR từng bit (số liệu trên slide) ────────
    let a: u32 = 0xFF;
    let b: u32 = 0x0F;
    println!("[2] {a:#010b} & {b:#010b} = {:#010b} = {}", a & b, a & b); // 15
    let a: u32 = 0x1A;
    println!("[2] {a:#010b} | {b:#010b} = {:#010b} = {}", a | b, a | b); // 0x1F
    println!("[2] {a:#010b} ^ {b:#010b} = {:#010b}", a ^ b); // khác nhau → 1
    // let c = true & 1;
    //     ⛔ error[E0277]: no implementation for `bool & {integer}`

    // ── 3. << : dịch trái, bên phải điền 0, bit tràn bên trái MẤT ───
    let v: u32 = 0xC0AB_CDEF;
    println!("[3] {v:#010X} << 2 = {:#010X}", v << 2); // 0x02AF37BC (2 bit "11" đầu bị mất)
    println!("[3] 1 << 3 = {}  (= 1 * 2^3)", 1 << 3);

    // Số có dấu: dịch trái có thể làm ĐỔI DẤU
    let s: i8 = -2; // 0b1111_1110 (bù 2)
    println!("[3] -2_i8 = {:#010b}", s);
    println!("[3] -2_i8 << 1 = {:4} ({:#010b})", s << 1, s << 1); // -4
    println!("[3] -2_i8 << 6 = {:4} ({:#010b})", s << 6, s << 6); // -128
    println!(
        "[3] -2_i8 << 7 = {:4} ({:#010b})  ← bit dấu bị đẩy ra ngoài",
        s << 7,
        s << 7
    );

    // ── 4. >> : dịch phải. u: điền 0 (logical) · i: chép bit dấu (arithmetic) ─
    let u: u8 = 0x80; // 1000_0000 = 128
    println!("[4] 0x80_u8 >> 2 = {:#010b} = {}", u >> 2, u >> 2); // 0010_0000 = 32
    let i = 0x80_u8 as i8; // cùng bit 1000_0000 nhưng là i8 → -128
    println!("[4] 0x80 as i8 = {i}, >> 2 = {:#010b} = {}", i >> 2, i >> 2); // 1110_0000 = -32
    println!("[4] -128 / 4 = {}  (>> n ≈ chia 2^n)", -128 / 4);

    // ── 5. Bài tập trong bài giảng: lấy bit 4..=12 của 0x00ABCDEF ───
    let data: u32 = 0x00AB_CDEF;
    let mask: u32 = 0x1FF << 4; // 9 bit số 1 (0x1FF) dịch lên vị trí bit 4
    let result = ((data & mask) >> 4) & 0x1FF;
    println!("[5] data   = {data:#034b}");
    println!("[5] mask   = {mask:#034b}");
    println!("[5] & mask = {:#034b}", data & mask);
    println!("[5] >> 4   = {result:#034b} = {result:#X}"); // 0xDE

    // ── 6. Embedded: set / clear / toggle / test bit thanh ghi (bổ sung) ─
    const LED_PIN: u32 = 5;
    let mut gpio_odr: u32 = 0b0000_0000;
    gpio_odr |= 1 << LED_PIN; // set bit 5
    println!("[6] set    bit 5: {gpio_odr:#010b}");
    gpio_odr ^= 1 << 1; // toggle bit 1
    println!("[6] toggle bit 1: {gpio_odr:#010b}");
    gpio_odr &= !(1 << LED_PIN); // clear bit 5 — C: &= ~(1 << 5)
    println!("[6] clear  bit 5: {gpio_odr:#010b}");
    let is_set = gpio_odr & (1 << 1) != 0; // Rust: & ưu tiên cao hơn != (Bài 15)
    println!("[6] bit 1 đang bật? {is_set}");

    // ── 7. ⚠️ Dịch quá số bit của kiểu ──────────────────────────────
    // let z: u8 = 1 << 8;
    //     ⛔ error: this arithmetic operation will overflow
    let n = 8; // giả sử tính lúc chạy
    let w: u8 = 0xFF;
    println!(
        "[7] 0xFF_u8 << 2 = {:#010b} (bit mất, KHÔNG panic) · checked_shl(8) = {:?} · wrapping_shl(8) = {}",
        w << 2,
        w.checked_shl(n),
        w.wrapping_shl(n)
    );
}
