//! Section 20 - Bài 159: [package] section of Cargo.toml, Semantic Versioning
//!
//! Chạy:      cargo run -q -p s20_159_semver
//! Chạy test: cargo test -p s20_159_semver
//!
//! Không dùng dependency nào (không cần mạng): tự viết bộ parse/so sánh SemVer
//! và luật "caret" (^) mà Cargo dùng cho `tokio = "1.35.1"`.

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Version {
    major: u64, // thứ tự field = thứ tự so sánh khi derive(PartialOrd, Ord)
    minor: u64,
    patch: u64,
}

impl Version {
    fn parse(s: &str) -> Result<Self, String> {
        let parts: Vec<&str> = s.trim().split('.').collect();
        if parts.len() != 3 {
            return Err(format!("'{s}': cần dạng MAJOR.MINOR.PATCH"));
        }
        let num = |p: &str| p.parse::<u64>().map_err(|e| format!("'{p}': {e}"));
        Ok(Version {
            major: num(parts[0])?,
            minor: num(parts[1])?,
            patch: num(parts[2])?,
        })
    }

    /// Luật caret của Cargo: "1.35.1" nghĩa là ^1.35.1
    ///   ^1.35.1 → >=1.35.1, <2.0.0   (MAJOR khác 0: giữ MAJOR)
    ///   ^0.2.3  → >=0.2.3,  <0.3.0   (MAJOR = 0: giữ MINOR)
    ///   ^0.0.3  → >=0.0.3,  <0.0.4   (0.0.x: giữ đúng PATCH)
    fn caret_upper_bound(self) -> Version {
        match (self.major, self.minor) {
            (0, 0) => Version {
                patch: self.patch + 1,
                ..self
            },
            (0, m) => Version {
                major: 0,
                minor: m + 1,
                patch: 0,
            },
            (m, _) => Version {
                major: m + 1,
                minor: 0,
                patch: 0,
            },
        }
    }

    fn caret_matches(self, candidate: Version) -> bool {
        candidate >= self && candidate < self.caret_upper_bound()
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// Loại thay đổi API → phải tăng phần nào của version
#[derive(Debug, Clone, Copy)]
enum Change {
    BreakingApi, // đổi/xóa hàm pub, đổi chữ ký...
    NewFeature,  // thêm API, không phá code cũ
    BugFix,      // sửa lỗi, API không đổi
}

fn bump(v: Version, change: Change) -> Version {
    match change {
        Change::BreakingApi => Version {
            major: v.major + 1,
            minor: 0,
            patch: 0,
        },
        Change::NewFeature => Version {
            minor: v.minor + 1,
            patch: 0,
            ..v
        },
        Change::BugFix => Version {
            patch: v.patch + 1,
            ..v
        },
    }
}

fn main() {
    // ── 1. Parse & so sánh ──────────────────────────────────────────
    let a = Version::parse("1.35.1").unwrap();
    let b = Version::parse("1.4.0").unwrap();
    println!(
        "[1] {a} vs {b}: {:?}  (so từng số, KHÔNG so chuỗi: 35 > 4)",
        a.cmp(&b)
    );
    println!("[1] parse(\"1.2\") = {:?}", Version::parse("1.2"));
    println!("[1] parse(\"1.x.0\") = {:?}", Version::parse("1.x.0"));

    // ── 2. Luật caret: phiên bản nào thỏa "x.y.z" trong Cargo.toml ───
    for (req, cands) in [
        ("1.35.1", ["1.35.0", "1.35.9", "1.99.0", "2.0.0"]),
        ("0.2.3", ["0.2.3", "0.2.9", "0.3.0", "1.0.0"]),
        ("0.0.3", ["0.0.3", "0.0.4", "0.1.0", "0.0.2"]),
    ] {
        let r = Version::parse(req).unwrap();
        let ok: Vec<String> = cands
            .iter()
            .map(|c| {
                let v = Version::parse(c).unwrap();
                format!("{c}{}", if r.caret_matches(v) { "✓" } else { "✗" })
            })
            .collect();
        println!(
            "[2] \"{req}\" = >={r}, <{} → {}",
            r.caret_upper_bound(),
            ok.join("  ")
        );
    }

    // ── 3. Embedded: thay đổi HAL nào cần tăng phần nào ───────────────
    let hal = Version::parse("2.1.4").unwrap();
    for (what, change) in [
        ("Sửa lỗi timeout I2C", Change::BugFix),
        ("Thêm hàm spi.transfer_in_place()", Change::NewFeature),
        (
            "Đổi uart.write(&[u8]) thành write(&[u8], timeout)",
            Change::BreakingApi,
        ),
    ] {
        println!("[3] {hal} + {what:<50} → {}", bump(hal, change));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(s: &str) -> Version {
        Version::parse(s).unwrap()
    }

    #[test]
    fn numeric_not_lexical_ordering() {
        assert!(v("1.10.0") > v("1.9.9"));
    }

    #[test]
    fn caret_rules_match_cargo_book() {
        assert!(v("1.35.1").caret_matches(v("1.99.0")));
        assert!(!v("1.35.1").caret_matches(v("2.0.0")));
        assert!(!v("0.2.3").caret_matches(v("0.3.0")));
        assert!(!v("0.0.3").caret_matches(v("0.0.4")));
    }

    #[test]
    fn bumps() {
        assert_eq!(v("3.0.0"), bump(v("2.1.4"), Change::BreakingApi));
        assert_eq!(v("2.2.0"), bump(v("2.1.4"), Change::NewFeature));
        assert_eq!(v("2.1.5"), bump(v("2.1.4"), Change::BugFix));
    }
}
