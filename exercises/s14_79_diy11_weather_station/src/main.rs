//! Section 14 - Bài 79: Exercise-diy-11 — Weather Station (struct + enum + Vec)
//!
//! Chạy:      cargo run -q -p s14_79_diy11_weather_station
//! Chạy test: cargo test -p s14_79_diy11_weather_station
//!
//! Tên struct/method theo khung code của khóa (niekiran-Rust/solutions/exercise-diy-11);
//! phần update (khóa để todo!()) được viết đầy đủ. Logic thuần (trả String/Option) tách
//! khỏi I/O (stdin/stdout) để unit test được.

use std::io::Write;

// ════════════════════════ LOGIC (test được) ═════════════════════════

#[derive(Debug, Clone, Copy, PartialEq)]
enum WeatherCondition {
    Sunny,
    Cloudy,
    Rainy,
    Snowy,
    Unknown,
}

impl WeatherCondition {
    /// "It's raining today" → Rainy (tìm từ khóa, không phân biệt hoa thường)
    fn from_description(desc: &str) -> Self {
        let d = desc.to_uppercase();
        if d.contains("SNOW") {
            WeatherCondition::Snowy
        } else if d.contains("RAIN") {
            WeatherCondition::Rainy
        } else if d.contains("CLOUD") {
            WeatherCondition::Cloudy
        } else if d.contains("SUN") {
            WeatherCondition::Sunny
        } else {
            WeatherCondition::Unknown
        }
    }

    fn symbol(self) -> char {
        match self {
            WeatherCondition::Cloudy => '\u{2601}',  // ☁
            WeatherCondition::Sunny => '\u{2600}',   // ☀
            WeatherCondition::Snowy => '\u{2603}',   // ☃
            WeatherCondition::Rainy => '\u{2614}',   // ☔
            WeatherCondition::Unknown => '\u{2613}', // ☓
        }
    }
}

/// Thành phần (composition) của CityWeather — không tồn tại độc lập
struct Weather {
    temperature: f32,
    humidity: u32,
    condition: WeatherCondition, // phụ thuộc (dependency) vào enum
}

impl Weather {
    fn new(temperature: f32, humidity: u32, condition: WeatherCondition) -> Self {
        Self {
            temperature,
            humidity,
            condition,
        }
    }

    fn update_temperature(&mut self, temperature: f32) {
        self.temperature = temperature;
    }

    fn update_humidity(&mut self, humidity: u32) {
        self.humidity = humidity;
    }

    fn update_condition(&mut self, condition: WeatherCondition) {
        self.condition = condition;
    }

    fn display(&self) -> String {
        format!(
            "Temperature: {:<10} Humidity: {:<10} Condition: {:<10} {}",
            format!("{}°C", self.temperature),
            format!("{}%", self.humidity),
            format!("{:?}", self.condition),
            self.condition.symbol()
        )
    }
}

struct CityWeather {
    city: String,
    weather: Weather, // chứa THEO GIÁ TRỊ → composition
}

impl CityWeather {
    fn new(city: &str, weather: Weather) -> Self {
        Self {
            city: city.to_string(),
            weather,
        }
    }

    fn display(&self) -> String {
        format!("City: {:<20} {}", self.city, self.weather.display())
    }
}

struct WeatherStation {
    cities: Vec<CityWeather>, // sở hữu các CityWeather
}

impl WeatherStation {
    fn new() -> Self {
        Self { cities: Vec::new() }
    }

    fn add_city(&mut self, city_weather: CityWeather) -> String {
        self.cities.push(city_weather);
        "✓ Weather report added successfully".to_string()
    }

    fn find_city(&self, city: &str) -> Option<&CityWeather> {
        // so tên không phân biệt hoa thường
        self.cities
            .iter()
            .find(|cw| cw.city.eq_ignore_ascii_case(city))
    }

    fn find_city_mut(&mut self, city: &str) -> Option<&mut CityWeather> {
        self.cities
            .iter_mut()
            .find(|cw| cw.city.eq_ignore_ascii_case(city))
    }

    fn list_cities(&self) -> String {
        if self.cities.is_empty() {
            return "Nothing to display".to_string();
        }
        let mut out = String::new();
        for city_weather in &self.cities {
            out.push_str(&city_weather.display());
            out.push('\n');
        }
        out.pop(); // bỏ '\n' cuối
        out
    }

    /// Cập nhật báo cáo của 1 thành phố (phần khóa để todo!())
    fn update_city(&mut self, city: &str, weather: Weather) -> String {
        match self.find_city_mut(city) {
            Some(cw) => {
                // cập nhật TỪNG PHẦN qua các method &mut self của Weather
                cw.weather.update_temperature(weather.temperature);
                cw.weather.update_humidity(weather.humidity);
                cw.weather.update_condition(weather.condition);
                format!("✓ Weather report of {} updated", cw.city)
            }
            None => "City not found!".to_string(),
        }
    }
}

// ════════════════════════ I/O (giao diện) ═══════════════════════════

fn display_prompt() {
    print!(
        r"
\\\\\\Simple Weather Station\\\\\\\\\\
\\\\\\Display all weather reports -- 0
\\\\\\Add a new weather report    -- 1
\\\\\\Display city weather report -- 2
\\\\\\Update weather report       -- 3
\\\\\\Exit                        -- any other number
\\\\\\\\\\\\\\\\\\\\\\\\\\\\\\\\\\\\\\
Enter your choice: "
    );
    stdout_flush();
}

fn prompt(msg: &str) -> String {
    print!("{msg}");
    stdout_flush();
    stdin_read_string()
}

fn read_weather_from_user() -> Weather {
    let temperature = prompt("Enter temperature(°C): ")
        .parse::<f32>()
        .expect("Error while converting string to f32");
    let humidity = prompt("Enter humidity(%): ")
        .parse::<u32>()
        .expect("Error while converting string to u32");
    let desc = prompt("Describe weather condition: ");
    Weather::new(
        temperature,
        humidity,
        WeatherCondition::from_description(&desc),
    )
}

fn main() {
    let mut weather_station = WeatherStation::new();

    loop {
        display_prompt();
        let choice = stdin_read_string().parse::<u32>().unwrap_or(u32::MAX);
        println!();

        match choice {
            0 => println!("{}", weather_station.list_cities()),
            1 => {
                let city = prompt("Enter city name: ");
                let weather = read_weather_from_user();
                println!(
                    "{}",
                    weather_station.add_city(CityWeather::new(&city, weather))
                );
            }
            2 => {
                let city = prompt("Enter city name: ");
                match weather_station.find_city(&city) {
                    Some(cw) => println!("{}", cw.display()),
                    None => println!("City not found!"),
                }
            }
            3 => {
                let city = prompt("Enter city name: ");
                if weather_station.find_city(&city).is_some() {
                    let weather = read_weather_from_user();
                    println!("{}", weather_station.update_city(&city, weather));
                } else {
                    println!("City not found!");
                }
            }
            _ => {
                println!("Exiting...");
                break;
            }
        }

        print!("Press Enter key to continue...");
        stdout_flush();
        let _ = stdin_read_string();
    }
}

fn stdout_flush() {
    let _ = std::io::stdout().flush();
}

fn stdin_read_string() -> String {
    let mut input = String::new();
    std::io::stdin()
        .read_line(&mut input)
        .expect("Error reading from stdin");
    input.trim().to_string()
}

// ════════════════════════════ TEST ══════════════════════════════════

#[cfg(test)]
mod tests {
    use super::*;

    fn station_with_hanoi() -> WeatherStation {
        let mut ws = WeatherStation::new();
        ws.add_city(CityWeather::new(
            "Hanoi",
            Weather::new(31.0, 80, WeatherCondition::Rainy),
        ));
        ws
    }

    mod condition {
        use super::super::*;

        #[test]
        fn keywords_map_to_variants() {
            assert_eq!(
                WeatherCondition::Rainy,
                WeatherCondition::from_description("It's raining today")
            );
            assert_eq!(
                WeatherCondition::Snowy,
                WeatherCondition::from_description("SNOW storm")
            );
            assert_eq!(
                WeatherCondition::Cloudy,
                WeatherCondition::from_description("cloudy sky")
            );
            assert_eq!(
                WeatherCondition::Sunny,
                WeatherCondition::from_description("Sunny")
            );
        }

        #[test]
        fn unknown_description() {
            assert_eq!(
                WeatherCondition::Unknown,
                WeatherCondition::from_description("windy")
            );
            assert_eq!(
                WeatherCondition::Unknown,
                WeatherCondition::from_description("")
            );
        }
    }

    #[test]
    fn empty_station_has_nothing_to_display() {
        assert_eq!("Nothing to display", WeatherStation::new().list_cities());
    }

    #[test]
    fn add_then_find_is_case_insensitive() {
        let ws = station_with_hanoi();
        let cw = ws.find_city("hanoi").expect("city should exist");
        assert_eq!(31.0, cw.weather.temperature);
        assert!(ws.find_city("Hue").is_none());
    }

    #[test]
    fn update_changes_weather() {
        let mut ws = station_with_hanoi();
        let msg = ws.update_city("Hanoi", Weather::new(25.0, 60, WeatherCondition::Sunny));
        assert_eq!("✓ Weather report of Hanoi updated", msg);
        let w = &ws.find_city("Hanoi").unwrap().weather;
        assert_eq!(
            (25.0, 60, WeatherCondition::Sunny),
            (w.temperature, w.humidity, w.condition)
        );
    }

    #[test]
    fn update_unknown_city() {
        let mut ws = station_with_hanoi();
        assert_eq!(
            "City not found!",
            ws.update_city("Hue", Weather::new(0.0, 0, WeatherCondition::Unknown))
        );
    }

    #[test]
    fn weather_partial_updates() {
        let mut w = Weather::new(10.0, 50, WeatherCondition::Cloudy);
        w.update_temperature(12.5);
        w.update_humidity(55);
        w.update_condition(WeatherCondition::Snowy);
        assert!(w.display().contains("12.5°C"));
        assert!(w.display().contains("Snowy"));
    }
}
