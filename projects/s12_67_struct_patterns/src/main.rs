//! Section 12 - Bài 67: Pattern matching with Struct
//! Chạy: cargo run -q -p s12_67_struct_patterns
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

#[derive(Debug, Clone, Copy)]
struct Point {
    x: i32,
    y: i32,
}

struct Rectangle {
    width: u32,
    height: u32,
}

struct Person {
    name: String,
    age: u8,
}

/// Struct chứa &str cần lifetime 'a (học sau) — nhờ vậy pattern dùng literal được
struct PersonRef<'a> {
    name: &'a str,
    age: u8,
}

struct Rect {
    top_left: Point,
    bottom_right: Point,
}

/// Embedded: thanh ghi trạng thái đã giải mã
struct Status {
    ready: bool,
    error: bool,
    fifo_level: u8,
}

fn describe_point(p: Point) -> String {
    match p {
        // tên trong { } là TÊN FIELD; x1 là biến mới nhận giá trị của x
        Point { x: x1, .. } if x1 == 20 => format!("x = 20 (x1 = {x1})"),
        // giá trị cụ thể trong pattern
        Point { x: 0, y: 0 } => "gốc tọa độ".to_string(),
        // bổ sung: vừa so giá trị vừa gắn tên
        Point {
            x: 0,
            y: y_val @ 1..=100,
        } => format!("trên trục y, y = {y_val}"),
        // shorthand: `y` = `y: y`
        Point { y, .. } if y < 0 => format!("dưới trục x (y = {y})"),
        // catch-all
        Point { .. } => "điểm khác".to_string(),
    }
    // Point { x1, .. }
    //     ⛔ error[E0026]: struct `Point` does not have a field named `x1`
    // Point { x @ 20, .. }
    //     ⛔ error: unexpected `@` in struct pattern
    //        help: consider replacing `new_name @ field_name` with `field_name: new_name`
    // (bỏ arm `Point { .. }`)
    //     ⛔ error[E0004]: non-exhaustive patterns: `Point { x: i32::MIN..=19_i32, .. }` ... not covered
}

fn shape(r: &Rectangle) -> &'static str {
    match r {
        Rectangle { width, height } if width == height => "square",
        _ => "rectangle",
    }
}

fn find(p: &Person) -> String {
    match p {
        Person { age: 30, .. } => "30 tuổi".to_string(),
        // name: &String; String so được với &str
        Person { name, age: 35 } if name == "Ram" => "Ram, 35 tuổi".to_string(),
        // Person { name: "Ram", age: 35 }
        //     ⛔ error[E0308]: mismatched types — expected `String`, found `&str`
        // Person { age: 35, .., }
        //     ⛔ error: expected `}`, found `,`    (`..` phải ở cuối, không có dấu phẩy)
        // Person { age: 35, _ }
        //     ⛔ error: expected field pattern, found `_`  — help: use `..`
        Person { name: _, age } => format!("ai đó {age} tuổi"),
    }
}

fn find_ref(p: &PersonRef) -> &'static str {
    match p {
        PersonRef {
            name: "Ram",
            age: 35,
        } => "PersonRef: đúng Ram 35", // literal OK với &str
        _ => "PersonRef: không khớp",
    }
}

fn corner(r: &Rect) -> &'static str {
    match r {
        // struct lồng nhau: x == 0 → góc trên-trái nằm trên TRỤC Y
        Rect {
            top_left: Point { x: 0, .. },
            ..
        } => "góc trên-trái nằm trên trục y",
        _ => "góc trên-trái ở chỗ khác",
    }
}

fn check_status(s: &Status) -> String {
    match s {
        Status { error: true, .. } => "LỖI phần cứng".to_string(),
        Status {
            ready: true,
            fifo_level: n @ 1..,
            ..
        } => format!("sẵn sàng, FIFO có {n} byte"),
        Status { ready: true, .. } => "sẵn sàng, FIFO rỗng".to_string(),
        Status { ready: false, .. } => "đang bận".to_string(),
    }
}

fn main() {
    // ── 1. Point ─────────────────────────────────────────────────────
    for p in [
        Point { x: 20, y: 30 },
        Point { x: 0, y: 0 },
        Point { x: 0, y: 7 },
        Point { x: 5, y: -3 },
        Point { x: 5, y: 5 },
    ] {
        println!("[1] {p:?} → {}", describe_point(p));
    }

    // ── 2. Rectangle: hình vuông? ────────────────────────────────────
    let sq = Rectangle {
        width: 4,
        height: 4,
    };
    let rc = Rectangle {
        width: 4,
        height: 2,
    };
    println!("[2] 4x4 → {}, 4x2 → {}", shape(&sq), shape(&rc));

    // ── 3. Person: field String ──────────────────────────────────────
    for (name, age) in [("Ram", 30), ("Ram", 35), ("Shyam", 35)] {
        let p = Person {
            name: name.to_string(),
            age,
        };
        println!("[3] {name} {age} → {}", find(&p));
    }
    let pr = PersonRef {
        name: "Ram",
        age: 35,
    };
    println!("[3] {} ({})", find_ref(&pr), pr.name);

    // ── 4. Struct lồng nhau ──────────────────────────────────────────
    let r = Rect {
        top_left: Point { x: 0, y: 10 },
        bottom_right: Point { x: 8, y: 0 },
    };
    println!("[4] {} (bottom_right = {:?})", corner(&r), r.bottom_right);

    // ── 5. if let / let destructuring ────────────────────────────────
    let p = Point { x: 0, y: 42 };
    if let Point { x: 0, y } = p {
        println!("[5] if let: x = 0, y = {y}");
    }
    let Point { x, y } = p; // tách struct thành 2 biến
    println!("[5] let Point {{ x, y }} = p → x = {x}, y = {y}");

    // ── 6. Embedded: thanh ghi trạng thái ────────────────────────────
    for s in [
        Status {
            ready: true,
            error: false,
            fifo_level: 3,
        },
        Status {
            ready: true,
            error: false,
            fifo_level: 0,
        },
        Status {
            ready: false,
            error: true,
            fifo_level: 0,
        },
    ] {
        println!(
            "[6] ready={} error={} fifo={} → {}",
            s.ready,
            s.error,
            s.fifo_level,
            check_status(&s)
        );
    }
}
