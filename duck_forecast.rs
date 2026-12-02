fn main() {
    let weather = std::env::args().nth(1);
    let advice = match weather.as_deref() {
        Some("rain") => "Ideal puddle conditions. Cancel your plans.",
        Some("sun") => "Find a shady pond and bring snacks.",
        _ => "Cloudy with a chance of quacks.",
    };

    println!("Duck forecast: {advice}");
}
