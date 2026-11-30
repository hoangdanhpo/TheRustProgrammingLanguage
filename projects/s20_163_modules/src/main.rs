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
