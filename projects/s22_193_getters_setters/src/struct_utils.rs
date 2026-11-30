//! struct_utils.rs — sinh struct/new (bài 192) + getter/setter (bài 193)

#[macro_export]
macro_rules! make_struct_with_new {
    ( $( struct $struct_name:ident { $( $field:ident : $ty:ty ),* $(,)? } ),* $(,)? ) => {
        $(
            struct $struct_name { $( $field: $ty ),* }
            impl $struct_name {
                pub fn new( $( $field: $ty ),* ) -> Self { Self { $( $field ),* } }
            }
        )*
    };
}

/// Sinh `get_<field>(&self) -> &T` — cần paste! để ghép tên `get_` + `$field`
#[macro_export]
macro_rules! generate_getters {
    ( $( struct $struct_name:ident { $( $field:ident : $ty:ty ),* $(,)? } ),* $(,)? ) => {
        ::paste::paste! {
            $(
                impl $struct_name {
                    $(
                        pub fn [<get_ $field>](&self) -> &$ty {
                            &self.$field
                        }
                    )*
                }
            )*
        }
    };
}

/// Sinh `set_<field>(&mut self, value: T)`
#[macro_export]
macro_rules! generate_setters {
    ( $( struct $struct_name:ident { $( $field:ident : $ty:ty ),* $(,)? } ),* $(,)? ) => {
        ::paste::paste! {
            $(
                impl $struct_name {
                    $(
                        pub fn [<set_ $field>](&mut self, value: $ty) {
                            self.$field = value;
                        }
                    )*
                }
            )*
        }
    };
}

/// (bổ sung) Gộp tất cả: struct + new + getter + setter trong MỘT macro
#[macro_export]
macro_rules! make_data_struct {
    ( $( $(#[$meta:meta])* struct $name:ident { $( $field:ident : $ty:ty ),* $(,)? } ),* $(,)? ) => {
        ::paste::paste! {
            $(
                $(#[$meta])*
                struct $name { $( $field: $ty ),* }
                impl $name {
                    pub fn new( $( $field: $ty ),* ) -> Self { Self { $( $field ),* } }
                    $(
                        pub fn [<get_ $field>](&self) -> &$ty { &self.$field }
                        pub fn [<set_ $field>](&mut self, value: $ty) { self.$field = value; }
                    )*
                }
            )*
        }
    };
}
