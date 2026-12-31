/// Declare a set of causes with their stable numbers, their names and their list.
macro_rules! numbered_codes {
    (
        $(#[$enumeration:meta])*
        $set:ident {
            $($(#[$documentation:meta])* $name:ident = $number:literal,)*
        }
    ) => {
        $(#[$enumeration])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        #[repr(i32)]
        pub enum $set {
            $($(#[$documentation])* $name = $number,)*
        }

        impl $set {
            /// Every code, in the order of their numbers.
            pub const ALL: &[Self] = &[$(Self::$name,)*];
        }

        impl crate::FailureCode for $set {
            fn number(self) -> i32 {
                self as i32
            }

            fn name(self) -> &'static str {
                match self {
                    $(Self::$name => stringify!($name),)*
                }
            }
        }
    };
}
