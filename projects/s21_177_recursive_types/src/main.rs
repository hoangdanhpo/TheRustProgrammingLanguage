//! Section 21 - Bài 177: Enabling recursive types using Box<T>
//! Chạy: cargo run -q -p s21_177_recursive_types
//!
//! Các dòng ⛔ là code KHÔNG compile được — bỏ comment để tự xem lỗi.

// ── 1. Kiểu đệ quy qua Vec: compile được (Vec đã là indirection) ──────
#[derive(Debug)]
enum FileSystemNode {
    File(String),
    Directory(String, Vec<FileSystemNode>),
}

// ── 2. Kiểu đệ quy "trực tiếp": kích thước vô hạn ──────────────────────
// struct Node { data: i32, next: Node }
//     ⛔ error[E0072]: recursive type `Node` has infinite size
//        help: insert some indirection (e.g., a `Box`, `Rc`, or `&`) to break the cycle

// ── 3. Sửa bằng Option<Box<Node>> ─────────────────────────────────────
#[derive(Debug)]
struct Node {
    data: i32,
    next: Option<Box<Node>>,
}

// ── (bổ sung) Cons list cổ điển ───────────────────────────────────────
#[derive(Debug)]
enum List {
    Cons(i32, Box<List>),
    Nil,
}

impl List {
    fn sum(&self) -> i32 {
        match self {
            List::Cons(v, rest) => v + rest.sum(),
            List::Nil => 0,
        }
    }
}

fn main() {
    // 3. Hai node của bài giảng
    let node4 = Node {
        data: 50,
        next: None,
    };
    let node3 = Node {
        data: 40,
        next: Some(Box::new(node4)),
    };
    println!("[3] node3 = {node3:#?}");

    // 4. (bổ sung) Kích thước
    println!(
        "[4] size_of: Node = {} B, Box<Node> = {} B, Option<Box<Node>> = {} B, FileSystemNode = {} B",
        size_of::<Node>(),
        size_of::<Box<Node>>(),
        size_of::<Option<Box<Node>>>(),
        size_of::<FileSystemNode>()
    );

    // 5. (bổ sung) Dựng list từ mảng bằng fold (thêm vào đầu)
    let head: Option<Box<Node>> = [10, 20, 30, 40]
        .iter()
        .rev()
        .fold(None, |next, &data| Some(Box::new(Node { data, next })));

    // 6. (bổ sung) Duyệt bằng while let
    let mut cur = &head;
    let mut sum = 0;
    print!("[6] list:");
    while let Some(n) = cur {
        print!(" {} ->", n.data);
        sum += n.data;
        cur = &n.next;
    }
    println!(" None   (sum = {sum})");

    // push_front
    let head = Some(Box::new(Node {
        data: 0,
        next: head,
    }));
    println!("[6] sau push_front: đầu = {}", head.as_ref().unwrap().data);

    // 7. (bổ sung) Cây thư mục, in đệ quy
    let root = FileSystemNode::Directory(
        "firmware".into(),
        vec![
            FileSystemNode::File("Cargo.toml".into()),
            FileSystemNode::Directory(
                "src".into(),
                vec![
                    FileSystemNode::File("main.rs".into()),
                    FileSystemNode::Directory(
                        "drivers".into(),
                        vec![FileSystemNode::File("uart.rs".into())],
                    ),
                ],
            ),
        ],
    );
    println!("[7] cây thư mục:");
    print_tree(&root, 1);
    println!("[7] tổng số file = {}", count_files(&root));

    // 8. (bổ sung) Cons list
    let list = List::Cons(1, Box::new(List::Cons(2, Box::new(List::Nil))));
    println!("[8] cons list = {list:?}, sum = {}", list.sum());

    // 9. (bổ sung) List rất dài: Drop lặp thay vì đệ quy
    let long = build_long(100_000);
    println!("[9] dựng list 100000 node xong, giải phóng bằng drop lặp...");
    drop_iterative(long);
    println!("[9] xong, không tràn stack");
}

fn print_tree(node: &FileSystemNode, depth: usize) {
    let pad = "  ".repeat(depth);
    match node {
        FileSystemNode::File(name) => println!("{pad}📄 {name}"),
        FileSystemNode::Directory(name, children) => {
            println!("{pad}📁 {name}/");
            for c in children {
                print_tree(c, depth + 1); // hàm tự gọi chính nó
            }
        }
    }
}

fn count_files(node: &FileSystemNode) -> usize {
    match node {
        FileSystemNode::File(_) => 1,
        FileSystemNode::Directory(_, children) => children.iter().map(count_files).sum(),
    }
}

fn build_long(n: i32) -> Option<Box<Node>> {
    let mut head = None;
    for data in 0..n {
        head = Some(Box::new(Node { data, next: head }));
    }
    head
}

/// Tháo từng node ra trước khi drop → không đệ quy
fn drop_iterative(mut cur: Option<Box<Node>>) {
    while let Some(mut node) = cur {
        cur = node.next.take(); // node giờ không còn trỏ tiếp → drop không đệ quy
    }
}
