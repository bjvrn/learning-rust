fn main() {
    let temperature = 23.0;
    let f_to_c = fahrenheit_to_celsius(temperature);
    let c_to_f = celsius_to_fahrenheit(temperature);

    println!("{temperature} °F to celsius is: {f_to_c} °C");
    println!("{temperature} °C to fahrenheit is: {c_to_f} °F");
}

fn fahrenheit_to_celsius(temperature: f64) -> f64 {
    (temperature - 32.0) * 5.0 / 9.0
}

fn celsius_to_fahrenheit(temperature: f64) -> f64 {
    (temperature * 9.0 / 5.0) + 32.0
}