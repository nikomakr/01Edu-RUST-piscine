pub fn farhenheit_to_celsius(f: f64) -> f64 {
    (f - 32.0) / (9.0 /5.0)
}

pub fn celsius_to_farhenheit(c: f64) -> f64 {
    (c * (9.0 / 5.0)) + 32.0
}