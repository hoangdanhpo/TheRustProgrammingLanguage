//! Exercise-diy-12: Inventory — thay panic! bằng Result + InventoryError
//!
//! Chạy bản Result (mặc định):   cargo run -q -p s15_103_diy12_inventory
//! Chạy bản panic (TRƯỚC khi sửa): cargo run -q -p s15_103_diy12_inventory -- panic
//! Chạy test:                      cargo test -p s15_103_diy12_inventory

use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
struct Item {
    id: u32,
    name: String,
    quantity: u32,
    price: f64,
}

// ════════════════════════════════════════════════════════════════════
// TRƯỚC: bản dùng panic! (dựng lại theo cấu trúc lời giải của khóa)
// ════════════════════════════════════════════════════════════════════
mod panic_version {
    use super::Item;
    use std::collections::HashMap;

    pub struct Inventory {
        items: HashMap<u32, Item>,
        next_item_id: u32,
    }

    impl Inventory {
        pub fn new() -> Self {
            Inventory {
                items: HashMap::new(),
                next_item_id: 1,
            }
        }

        pub fn add_item(&mut self, name: String, quantity: u32, price: f64) {
            if self.items.values().any(|item| item.name == name) {
                panic!("Item '{name}' already exists"); // ❌ dừng cả chương trình
            }
            let id = self.next_item_id;
            self.next_item_id += 1;
            self.items.insert(
                id,
                Item {
                    id,
                    name,
                    quantity,
                    price,
                },
            );
        }

        pub fn delete_item(&mut self, id: u32) {
            if self.items.remove(&id).is_none() {
                panic!("Item with id {id} not found"); // ❌
            }
        }
    }
}

// ════════════════════════════════════════════════════════════════════
// SAU: kiểu lỗi riêng + mọi method trả về Result
// ════════════════════════════════════════════════════════════════════

/// Mỗi variant tương ứng một chỗ panic! cũ, mang theo dữ liệu để báo lỗi rõ ràng
#[derive(Debug, PartialEq)]
enum InventoryError {
    ItemNotFound(u32),        // không có id này
    ItemNameNotFound(String), // không có tên này
    DuplicateItem(String),    // tên đã tồn tại
    InvalidPrice(f64),        // giá âm / NaN (bổ sung)
    InsufficientStock {
        // bán nhiều hơn số đang có (bổ sung)
        id: u32,
        requested: u32,
        available: u32,
    },
}

/// Display: thông báo cho NGƯỜI DÙNG đọc ({} thay vì {:?})
impl fmt::Display for InventoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            InventoryError::ItemNotFound(id) => write!(f, "item with id {id} not found"),
            InventoryError::ItemNameNotFound(name) => write!(f, "item '{name}' not found"),
            InventoryError::DuplicateItem(name) => write!(f, "item '{name}' already exists"),
            InventoryError::InvalidPrice(p) => write!(f, "invalid price {p} (must be >= 0)"),
            InventoryError::InsufficientStock {
                id,
                requested,
                available,
            } => write!(
                f,
                "not enough stock for item {id}: requested {requested}, available {available}"
            ),
        }
    }
}

/// Đánh dấu đây là một kiểu lỗi chuẩn (dùng được với Box<dyn Error>, ...)
impl std::error::Error for InventoryError {}

struct Inventory {
    items: HashMap<u32, Item>,
    next_item_id: u32,
}

impl Inventory {
    fn new() -> Self {
        Inventory {
            items: HashMap::new(),
            next_item_id: 1,
        }
    }

    /// Thêm hàng → trả về id mới
    fn add_item(&mut self, name: &str, quantity: u32, price: f64) -> Result<u32, InventoryError> {
        if self.items.values().any(|item| item.name == name) {
            return Err(InventoryError::DuplicateItem(name.to_string()));
        }
        if price.is_nan() || price < 0.0 {
            return Err(InventoryError::InvalidPrice(price));
        }
        let id = self.next_item_id;
        self.next_item_id += 1;
        self.items.insert(
            id,
            Item {
                id,
                name: name.to_string(),
                quantity,
                price,
            },
        );
        Ok(id)
    }

    fn update_item(
        &mut self,
        id: u32,
        name: Option<&str>,
        quantity: Option<u32>,
        price: Option<f64>,
    ) -> Result<(), InventoryError> {
        if let Some(p) = price
            && (p.is_nan() || p < 0.0)
        {
            return Err(InventoryError::InvalidPrice(p));
        }
        let item = self
            .items
            .get_mut(&id)
            .ok_or(InventoryError::ItemNotFound(id))?; // Option → Result, rồi ? để trả lỗi sớm
        if let Some(name) = name {
            item.name = name.to_string();
        }
        if let Some(quantity) = quantity {
            item.quantity = quantity;
        }
        if let Some(price) = price {
            item.price = price;
        }
        Ok(())
    }

    /// Xóa → trả về món đã xóa
    fn delete_item(&mut self, id: u32) -> Result<Item, InventoryError> {
        self.items
            .remove(&id)
            .ok_or(InventoryError::ItemNotFound(id))
    }

    /// Bán hàng: trừ tồn kho (bổ sung)
    fn sell(&mut self, id: u32, qty: u32) -> Result<u32, InventoryError> {
        let item = self
            .items
            .get_mut(&id)
            .ok_or(InventoryError::ItemNotFound(id))?;
        if qty > item.quantity {
            return Err(InventoryError::InsufficientStock {
                id,
                requested: qty,
                available: item.quantity,
            });
        }
        item.quantity -= qty;
        Ok(item.quantity) // còn lại bao nhiêu
    }

    /// Liệt kê (sắp theo id để output ổn định — HashMap không có thứ tự)
    fn list_items(&self) -> Result<Vec<&Item>, InventoryError> {
        let mut v: Vec<&Item> = self.items.values().collect();
        v.sort_by_key(|item| item.id);
        Ok(v)
    }

    fn find_item(&self, name: &str) -> Result<&Item, InventoryError> {
        self.items
            .values()
            .find(|item| item.name == name)
            .ok_or_else(|| InventoryError::ItemNameNotFound(name.to_string()))
    }
}

/// Toàn bộ luồng chính — lỗi đầu tiên sẽ được `?` trả về cho main
fn run(inventory: &mut Inventory) -> Result<(), InventoryError> {
    let laptop = inventory.add_item("Laptop", 10, 999.99)?;
    let phone = inventory.add_item("Smartphone", 20, 499.99)?;
    println!("[run] added Laptop (id {laptop}), Smartphone (id {phone})");

    inventory.update_item(laptop, Some("Gaming Laptop"), None, Some(1299.99))?;
    let left = inventory.sell(laptop, 3)?;
    println!("[run] sold 3 Gaming Laptop → {left} left");

    for item in inventory.list_items()? {
        println!("[run] {item:?}");
    }

    inventory.sell(phone, 50)?; // ❌ lỗi ở đây → ? trả Err về ngay, các dòng sau không chạy
    println!("[run] (dòng này không bao giờ được in)");
    Ok(())
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("panic") {
        let mut inv = panic_version::Inventory::new();
        inv.add_item("Laptop".to_string(), 10, 999.99);
        println!("[panic] added Laptop");
        inv.delete_item(42); // id không tồn tại → panic, chương trình CHẾT
        println!("[panic] (dòng này không bao giờ được in)");
        return;
    }

    let mut inventory = Inventory::new();

    // ── 1. Xử lý từng lỗi bằng match / if let ──────────────────────
    match inventory.add_item("Laptop", 10, 999.99) {
        Ok(id) => println!("[1] Item added! (id {id})"),
        Err(e) => println!("[1] Error: {e}"),
    }
    match inventory.add_item("Laptop", 5, 899.99) {
        Ok(id) => println!("[1] Item added! (id {id})"),
        Err(e) => println!("[1] Error: {e}"), // Display
    }
    if let Err(e) = inventory.add_item("Mouse", 5, -1.0) {
        println!("[1] Error: {e}  (Debug: {e:?})");
    }
    if let Err(e) = inventory.delete_item(42) {
        println!("[1] Error: {e}");
    }
    match inventory.find_item("Business Laptop") {
        Ok(item) => println!("[1] Found: {item:?}"),
        Err(e) => println!("[1] Error: {e}"),
    }
    match inventory.delete_item(1) {
        Ok(item) => println!("[1] Deleted: {item:?}"),
        Err(e) => println!("[1] Error: {e}"),
    }

    // ── 2. Dùng ? trong một hàm trả Result ─────────────────────────
    let mut inventory = Inventory::new();
    if let Err(e) = run(&mut inventory) {
        println!("[2] run() failed: {e}");
        println!("[2] chương trình vẫn chạy tiếp, dữ liệu còn nguyên:");
        for item in inventory.list_items().unwrap_or_default() {
            println!("[2]   {item:?}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Inventory {
        let mut inv = Inventory::new();
        inv.add_item("Laptop", 10, 999.99).unwrap();
        inv
    }

    #[test]
    fn add_item_should_be_ok() {
        let mut inv = Inventory::new();
        assert_eq!(Ok(1), inv.add_item("Test Item", 10, 9.99));
    }

    #[test]
    fn add_duplicate_is_error() {
        let mut inv = sample();
        assert_eq!(
            Err(InventoryError::DuplicateItem("Laptop".to_string())),
            inv.add_item("Laptop", 1, 1.0)
        );
    }

    #[test]
    fn negative_price_is_error() {
        let mut inv = Inventory::new();
        assert_eq!(
            Err(InventoryError::InvalidPrice(-1.0)),
            inv.add_item("X", 1, -1.0)
        );
    }

    #[test]
    fn update_unknown_id_is_error() {
        let mut inv = sample();
        assert_eq!(
            Err(InventoryError::ItemNotFound(9)),
            inv.update_item(9, None, Some(1), None)
        );
    }

    #[test]
    fn delete_unknown_id_is_error_and_known_id_returns_item() {
        let mut inv = sample();
        assert_eq!(Err(InventoryError::ItemNotFound(9)), inv.delete_item(9));
        assert_eq!("Laptop", inv.delete_item(1).unwrap().name);
    }

    #[test]
    fn find_unknown_name_is_error() {
        let inv = sample();
        assert_eq!(
            Err(InventoryError::ItemNameNotFound("Phone".to_string())),
            inv.find_item("Phone")
        );
    }

    #[test]
    fn sell_too_many_is_error_and_stock_unchanged() {
        let mut inv = sample();
        assert_eq!(
            Err(InventoryError::InsufficientStock {
                id: 1,
                requested: 11,
                available: 10
            }),
            inv.sell(1, 11)
        );
        assert_eq!(10, inv.find_item("Laptop").unwrap().quantity);
        assert_eq!(Ok(7), inv.sell(1, 3));
    }

    #[test]
    fn display_messages_are_meaningful() {
        let e = InventoryError::InsufficientStock {
            id: 1,
            requested: 5,
            available: 2,
        };
        assert_eq!(
            "not enough stock for item 1: requested 5, available 2",
            e.to_string()
        );
    }

    #[test]
    #[should_panic(expected = "Item with id 42 not found")]
    fn old_panic_version_panics() {
        let mut inv = panic_version::Inventory::new();
        inv.delete_item(42);
    }
}
