//! build.rs — chạy TRƯỚC khi biên dịch crate (metaprogramming lúc build)
//! Ở đây: "nướng" thông tin build vào binary qua biến môi trường lúc compile.

fn main() {
    let profile = std::env::var("PROFILE").unwrap_or_else(|_| "unknown".into());
    let target = std::env::var("TARGET").unwrap_or_else(|_| "unknown".into());
    // Dòng `cargo:rustc-env=KEY=VALUE` → trong code đọc bằng env!("KEY")
    println!("cargo:rustc-env=BUILD_INFO=profile={profile}, target={target}");
    // Chỉ chạy lại build.rs khi chính nó thay đổi
    println!("cargo:rerun-if-changed=build.rs");
}
