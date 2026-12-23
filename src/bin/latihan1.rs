fn celsius_ke_fahrenheit(c: f64) -> f64 {
    c * 9.0 / 5.0 + 32.0
}

fn main() {
    let celsius: f64 = 100.0;
    let fahrenheit: f64 = celsius_ke_fahrenheit(celsius);
    println!("{}°C = {}°F", celsius, fahrenheit);
}