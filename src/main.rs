use std::io;
use std::io::Write;

fn main() {
    print!("A: From Celsius to Fahrenheit\nB: From Fahrenheit to Celsius\n");
    io::stdout().flush().unwrap();

    let mut choice = String::new();
    io::stdin().read_line(&mut choice).expect("Failed to read line");

    let choice = choice.trim().to_uppercase();

    if choice == "A" {
        print!("Enter temperature in Celsius: ");
        io::stdout().flush().unwrap();

        let mut celsius = String::new();
        io::stdin().read_line(&mut celsius).expect("Failed to read line");

        let celsius: f64 = celsius.trim().parse().expect("Please enter a valid number");

        let fahrenheit = convert_to_fahrenheit(celsius);

        println!("{}°C is equal to {}°F", celsius, fahrenheit);

    } else if choice == "B" {
        print!("Enter temperature in Fahrenheit: ");
        io::stdout().flush().unwrap();

        let mut fahrenheit = String::new();
        io::stdin().read_line(&mut fahrenheit).expect("Failed to read line");

        let fahrenheit: f64 = fahrenheit.trim().parse().expect("Please enter a valid number");

        let celsius = convert_to_celsius(fahrenheit);

        println!("{}°F is equal to {}°C", fahrenheit, celsius);

    } else {
        println!("Invalid choice. Please select either A or B.");
    }
}

fn convert_to_celsius(fahrenheit: f64) -> f64 {
    (fahrenheit - 32.0) * 5.0 / 9.0
}

fn convert_to_fahrenheit(celsius: f64) -> f64 {
    (celsius * 9.0 / 5.0) + 32.0
}
