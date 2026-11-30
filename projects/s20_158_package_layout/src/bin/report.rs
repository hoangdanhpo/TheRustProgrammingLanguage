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
