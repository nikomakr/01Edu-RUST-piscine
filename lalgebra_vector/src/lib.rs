use std::ops::{Add, Mul};

pub trait Scalar: Copy + Add<Output = Self> + Mul<Output = Self> {
    fn zero() -> Self;
}

macro_rules! impl_scalar {
    ($($t:ty => $zero:expr);* $(;)?) => {
        $(
            impl Scalar for $t {
                fn zero() -> Self {
                    $zero
                }
            }
        )*
    };
}

impl_scalar! {
    i32 => 0;
    i64 => 0;
    u32 => 0;
    u64 => 0;
    f32 => 0.0;
    f64 => 0.0;
}

#[derive(Debug, PartialEq)]
pub struct Vector<T: Scalar>(pub Vec<T>);

impl<T: Scalar> Add for Vector<T> {
    type Output = Option<Vector<T>>;

    fn add(self, rhs: Self) -> Self::Output {
        if self.0.len() != rhs.0.len() {
            return None;
        }
        Some(Vector(
            self.0
                .iter()
                .zip(rhs.0.iter())
                .map(|(a, b)| *a + *b)
                .collect(),
        ))
    }
}

impl<T: Scalar> Vector<T> {
    pub fn dot(self, rhs: Self) -> Option<T> {
        if self.0.len() != rhs.0.len() {
            return None;
        }
        Some(
            self.0
                .into_iter()
                .zip(rhs.0)
                .fold(T::zero(), |acc, (a, b)| acc + a * b),
        )
    }
}
