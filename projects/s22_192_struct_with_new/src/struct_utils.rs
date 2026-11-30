//! struct_utils.rs — macro sinh struct + constructor new()

/// Sinh nhiều struct, mỗi struct kèm `pub fn new(...)`.
#[macro_export]
macro_rules! make_struct_with_new {
    (
        $(                                              // lặp: mỗi struct
            struct $struct_name:ident {
                $( $field:ident : $ty:ty ),* $(,)?      // lặp: mỗi field (0..n)
            }
        ),* $(,)?
    ) => {
        $(
            struct $struct_name {
                $( $field: $ty ),*
            }

            impl $struct_name {
                pub fn new( $( $field: $ty ),* ) -> Self {
                    Self { $( $field ),* }
                }
            }
        )*
    };
}

/// (bổ sung) Cho phép attribute (#[derive]) và visibility (pub)
#[macro_export]
macro_rules! make_struct_ex {
    (
        $(
            $(#[$meta:meta])*
            $vis:vis struct $struct_name:ident {
                $( $fvis:vis $field:ident : $ty:ty ),* $(,)?
            }
        )*
    ) => {
        $(
            $(#[$meta])*
            $vis struct $struct_name {
                $( $fvis $field: $ty ),*
            }

            impl $struct_name {
                #[allow(clippy::too_many_arguments)]
                $vis fn new( $( $field: $ty ),* ) -> Self {
                    Self { $( $field ),* }
                }
            }
        )*
    };
}

/// (bổ sung) Cài một trait cho nhiều kiểu — std làm y hệt cho i8..i128
#[macro_export]
macro_rules! impl_describe {
    ($( $t:ty ),* $(,)?) => {
        $(
            impl $crate::Describe for $t {
                fn describe() -> String {
                    format!("{} ({} byte)", stringify!($t), std::mem::size_of::<$t>())
                }
            }
        )*
    };
}
