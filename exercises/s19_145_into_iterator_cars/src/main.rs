//! Section 19 - Bài 145–147: Implementing Trait 'IntoIterator' for a custom type (CarCollection)
//! Chạy:      cargo run -q -p s19_145_into_iterator_cars
//! Chạy test: cargo test -p s19_145_into_iterator_cars

#[derive(Debug)]
struct Car {
    make: String,
    model: String,
    price: u32,
}

impl Car {
    fn new(make: &str, model: &str, price: u32) -> Self {
        Car {
            make: make.to_string(),
            model: model.to_string(),
            price,
        }
    }
}

struct CarCollection {
    cars: Vec<Car>,
    price_range: (u32, u32),
}

impl CarCollection {
    fn new(cars: Vec<Car>, price_range: (u32, u32)) -> Self {
        CarCollection { cars, price_range }
    }
}

// ── Bài 147 (giảng viên): theo GIÁ TRỊ — vec::IntoIter sở hữu các Car ─
struct CarPriceRangeIteratorByValue {
    remaining_cars: std::vec::IntoIter<Car>,
    price_range: (u32, u32),
}

impl Iterator for CarPriceRangeIteratorByValue {
    type Item = Car;
    fn next(&mut self) -> Option<Self::Item> {
        // Bản đầu của giảng viên:
        //   while let Some(car) = self.remaining_cars.next() {
        //       if car.price >= self.price_range.0 && car.price <= self.price_range.1 { return Some(car); }
        //   }
        //   None
        // (clippy manual_range_contains khuyên dùng (lo..=hi).contains(&x))
        let (lo, hi) = self.price_range;
        self.remaining_cars
            .find(|car| (lo..=hi).contains(&car.price))
    }
}

impl IntoIterator for CarCollection {
    type Item = Car;
    type IntoIter = CarPriceRangeIteratorByValue;
    fn into_iter(self) -> Self::IntoIter {
        CarPriceRangeIteratorByValue {
            remaining_cars: self.cars.into_iter(),
            price_range: self.price_range,
        }
    }
}

// ── Bài 148 (giảng viên): &CarCollection — mượn chỉ đọc ──────────────────────
struct CarPriceRangeIteratorByRef<'a> {
    remaining_cars: std::slice::Iter<'a, Car>,
    price_range: (u32, u32),
}

impl<'a> Iterator for CarPriceRangeIteratorByRef<'a> {
    type Item = &'a Car;
    fn next(&mut self) -> Option<Self::Item> {
        let (lo, hi) = self.price_range;
        self.remaining_cars
            .find(|car| (lo..=hi).contains(&car.price))
    }
}

impl<'a> IntoIterator for &'a CarCollection {
    type Item = &'a Car;
    type IntoIter = CarPriceRangeIteratorByRef<'a>;
    fn into_iter(self) -> Self::IntoIter {
        CarPriceRangeIteratorByRef {
            remaining_cars: self.cars.iter(),
            price_range: self.price_range,
        }
    }
}

// ── Bài 148 — bài tập về nhà (lời giải, bổ sung): &mut CarCollection ───────────────────
struct CarPriceRangeIteratorByMutRef<'a> {
    remaining_cars: std::slice::IterMut<'a, Car>,
    price_range: (u32, u32),
}

impl<'a> Iterator for CarPriceRangeIteratorByMutRef<'a> {
    type Item = &'a mut Car;
    fn next(&mut self) -> Option<Self::Item> {
        let (lo, hi) = self.price_range;
        self.remaining_cars
            .find(|car| (lo..=hi).contains(&car.price))
    }
}

impl<'a> IntoIterator for &'a mut CarCollection {
    type Item = &'a mut Car;
    type IntoIter = CarPriceRangeIteratorByMutRef<'a>;
    fn into_iter(self) -> Self::IntoIter {
        CarPriceRangeIteratorByMutRef {
            remaining_cars: self.cars.iter_mut(),
            price_range: self.price_range,
        }
    }
}

fn sample_cars() -> Vec<Car> {
    vec![
        Car::new("Toyota", "Vios", 9_000),
        Car::new("Honda", "City", 12_000),
        Car::new("Kia", "Morning", 8_500),
        Car::new("Ford", "Ranger", 25_000),
        Car::new("Hyundai", "i10", 10_000),
    ]
}

fn main() {
    // Theo giá trị: tiêu thụ car_collection_1
    let car_collection_1 = CarCollection::new(sample_cars(), (8000, 10000));
    println!("[1] for car in car_collection_1 (8000..=10000, theo giá trị):");
    for car in car_collection_1 {
        println!("    {car:?}");
    }

    // Theo &: car_collection_2 vẫn còn
    let mut car_collection_2 = CarCollection::new(sample_cars(), (8000, 10000));
    println!("[2] for car in &car_collection_2:");
    for car in &car_collection_2 {
        println!("    {} {} – {}", car.make, car.model, car.price);
    }

    // Theo &mut: giảm giá 5% các xe trong khoảng
    for car in &mut car_collection_2 {
        car.price = car.price * 95 / 100;
    }
    println!("[3] sau khi giảm 5% qua &mut (toàn bộ danh sách):");
    for car in &car_collection_2.cars {
        println!("    {} {} – {}", car.make, car.model, car.price);
    }

    // Đổi khoảng giá → chỉ một kết quả
    let narrow = CarCollection::new(sample_cars(), (11_000, 13_000));
    let found: Vec<String> = narrow.into_iter().map(|c| c.model).collect();
    println!("[4] khoảng 11000..=13000 → {found:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn by_value_filters_range() {
        let c = CarCollection::new(sample_cars(), (8000, 10000));
        let models: Vec<String> = c.into_iter().map(|c| c.model).collect();
        assert_eq!(vec!["Vios", "Morning", "i10"], models);
    }

    #[test]
    fn by_ref_keeps_collection() {
        let c = CarCollection::new(sample_cars(), (20_000, 30_000));
        assert_eq!(1, (&c).into_iter().count());
        assert_eq!(5, c.cars.len());
    }

    #[test]
    fn by_mut_only_touches_cars_in_range() {
        let mut c = CarCollection::new(sample_cars(), (8000, 10000));
        for car in &mut c {
            car.price = 0;
        }
        let prices: Vec<u32> = c.cars.iter().map(|c| c.price).collect();
        assert_eq!(vec![0, 12_000, 0, 25_000, 0], prices);
    }
}
