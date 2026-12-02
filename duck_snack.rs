fn main() {
    let weather = std::env::args().nth(1);
    let snack = match weather.as_deref() {
        Some("rain") => "a thermos of algae tea",
        Some("sun") => "a chilled pea popsicle",
        _ => "an emergency bag of frozen peas",
    };

    println!("Duck snack: {snack}.");
}
