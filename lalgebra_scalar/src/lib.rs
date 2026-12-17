use std::ops::{Add, Div, Mul, Sub};

pub trait Scalar: Add<Output = Self> + Sub<Output = Self> + Mul<Output = Self> + Div<Output = Self> + Sized {
    type Item;

    fn zero() -> Self::Item;
    fn one() -> Self::Item;
}

macro_rules! impl_scalar {
    ($($t:ty => $zero:expr, $one:expr);* $(;)?) => {
        $(
            impl Scalar for $t {
                type Item = $t;

                fn zero() -> Self::Item {
                    $zero
                }

                fn one() -> Self::Item {
                    $one
                }
            }
        )*
    };
}

impl_scalar! {
    u32 => 0, 1;
    u64 => 0, 1;
    i32 => 0, 1;
    i64 => 0, 1;
    f32 => 0.0, 1.0;
    f64 => 0.0, 1.0;
}
