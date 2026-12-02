use temperature_conv::*;

fn main() {
    println!("{} F = {} C", -459.67, farhenheit_to_celsius(-459.67));
    println!("{} C = {} F", 0.0, celsius_to_farhenheit(0.0));
}