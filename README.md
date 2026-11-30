# The Rust Programming Language — Ghi chú học tập

Kho lưu trữ tài liệu và source code khi học khóa **Master The Rust Programming Language: Beginner To Advanced** (FastBit Embedded Brain Academy).

## Cấu trúc

```
.
├── Cargo.toml          # Cargo workspace gom tất cả crate
├── rust-toolchain.toml # Ghim toolchain stable + rustfmt/clippy
├── notes/              # Ghi chú theo từng section (Markdown)
├── projects/           # Code demo theo bài giảng (mỗi bài một crate)
└── exercises/          # Bài tập tự làm
```

## Bắt đầu nhanh

```sh
cargo run -p s01_04_hello_world       # chạy crate hello world
cargo new projects/s02_variables      # tạo crate cho bài mới (tự vào workspace)
cargo new --lib exercises/ex01_xxx    # tạo crate dạng thư viện cho bài tập
cargo fmt && cargo clippy             # format + lint toàn bộ workspace
```

## Mục lục ghi chú

- [00 - Thiết lập môi trường](notes/00-setup.md)
- [Section 1: Introduction](notes/section01-introduction.md): memory safety, Cargo, Hello World, VS Code
- [Section 2: Prints](notes/section02-prints.md): print!/eprintln!/format!/write!, stdout vs stderr
- [Section 3: Variables and Data types](notes/section03-variables-datatypes.md): kiểu nguyên thủy, let/mut, type inference, trait
- [Section 4: Memory safety (contd.)](notes/section04-memory-safety-contd.md): buffer overflow, panic, memory leak, data race, type confusion
- [Section 5: Unit testing](notes/section05-unit-testing.md): cargo test, unit/integration/doc test, TDD vs TLD
- [Section 6: References and Slices](notes/section06-references-slices.md): reference, borrow, &/&mut, slice, fat pointer, slice methods
- [Section 7: Decision making](notes/section07-decision-making.md): if/else expression, match, if let, comparison, logical, bitwise operators
- [Section 8: Strings](notes/section08-strings.md): &str vs String, UTF-8, string slice, concat, indexing, Exercise-diy-7 (TDD)
- [Section 9: Ownership](notes/section09-ownership.md): move, copy, clone, &T Copy vs &mut T Move, call by value/reference
- [Section 10: Loops](notes/section10-loops.md): loop/break value/label, for..in, by value/&/&mut, while, while let, Exercise-diy-8
- [Section 11: Tuples](notes/section11-tuples.md): tuple, destructuring, so sánh, pattern matching, move khi match, ref, Exercise-diy-9/10
- [Section 12: Structs](notes/section12-structs.md): named/tuple/unit struct, Default, update syntax, move/copy, method, associated fn, constructor, pattern matching
- [Section 13: Enums](notes/section13-enums.md): enum + associated data, method, pattern matching, Option<T>, Result<T, E>
- [Section 14: Vectors and HashMaps](notes/section14-vectors-hashmaps.md): Vec (bộ nhớ, capacity, các method), VecDeque, HashMap, entry API, Exercise-diy-11
- [Section 15: Error handling](notes/section15-error-handling.md): Result, panic!, ?, ok_or, unwrap/expect, io::Error, ParseIntError, map_err, From, Exercise-diy-12
- [Section 16: Generics](notes/section16-generics.md): hàm/struct/enum generic, trait bound, where, turbofish, monomorphization, Exercise-diy-13 (stack)
- [Section 17: Lifetimes](notes/section17-lifetimes.md): scope vs lifetime, annotation, elision rules, struct/method lifetimes, const vs static
- [Section 18: Traits](notes/section18-traits.md): trait, default method, associated type, Display, trait bound, trait object, vtable, Box<dyn>
- [Section 19: Closures and Iterators](notes/section19-closures.md): closure, capture, Fn/FnMut/FnOnce, closure trong struct, Iterator/IntoIterator, custom iterator, map/filter/collect, FromIterator
- [Section 20: Packages, Crates and Modules](notes/section20-packages-crates-modules.md): package/crate, Cargo.toml, SemVer, dependencies & features, editions, module, privacy, mod.rs, re-export
- [Section 21: Smart Pointers and Raw Pointers](notes/section21-smart-pointers.md): *const/*mut, unsafe, Box<T>, DST, Box<[T]>, Box<dyn Trait>, into_raw/from_raw, recursive types, Rc/Weak, Deref/DerefMut, RefCell
- [Section 22: Macros](notes/section22-macros.md): metaprogramming, macro_rules!, token tree, fragment specifier, repetition, stringify!, macro_export, boilerplate (new/getter/setter, paste), hygiene — đang cập nhật
