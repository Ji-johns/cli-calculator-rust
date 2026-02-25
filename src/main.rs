use std::io::{self, Write};
use std::process;

fn main() {
    println!("=== CLI Calculator ===");
    println!("Operators: +, -, *, /, %, ^");
    println!("Type 'quit' or 'exit' to stop.\n");

    loop {
        // Show prompt
        print!("Enter expression (e.g. 10 + 5): ");
        io::stdout().flush().unwrap();

        // Read a line of input
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let input = input.trim();

        // Allow quitting
        if input.eq_ignore_ascii_case("quit") || input.eq_ignore_ascii_case("exit") {
            println!("Goodbye!");
            break;
        }

        // Split the input into parts
        let parts: Vec<&str> = input.split_whitespace().collect();

        if parts.len() != 3 {
            eprintln!("Error: Please enter exactly: <number1> <operator> <number2>");
            continue;
        }

        // Parse the first number
        let num1: f64 = match parts[0].parse() {
            Ok(n) => n,
            Err(_) => {
                eprintln!("Error: '{}' is not a valid number", parts[0]);
                continue;
            }
        };

        // Get the operator
        let operator = parts[1];

        // Parse the second number
        let num2: f64 = match parts[2].parse() {
            Ok(n) => n,
            Err(_) => {
                eprintln!("Error: '{}' is not a valid number", parts[2]);
                continue;
            }
        };

        // Perform the calculation
        match calculate(num1, operator, num2) {
            Ok(value) => println!("  = {}\n", value),
            Err(error) => eprintln!("Error: {}\n", error),
        }
    }

    process::exit(0);
}

/// Performs the calculation based on the operator
/// Returns Result type to handle errors
fn calculate(num1: f64, operator: &str, num2: f64) -> Result<f64, String> {
    match operator {
        "+" => Ok(num1 + num2),
        "-" => Ok(num1 - num2),
        "*" => Ok(num1 * num2),
        "/" => {
            if num2 == 0.0 {
                Err(String::from("Cannot divide by zero"))
            } else {
                Ok(num1 / num2)
            }
        }
        "%" => {
            if num2 == 0.0 {
                Err(String::from("Cannot perform modulo with zero"))
            } else {
                Ok(num1 % num2)
            }
        }
        "^" => Ok(num1.powf(num2)),
        _ => Err(format!("Unknown operator: '{}'. Use +, -, *, /, %, or ^", operator)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_addition() {
        assert_eq!(calculate(5.0, "+", 3.0).unwrap(), 8.0);
    }

    #[test]
    fn test_subtraction() {
        assert_eq!(calculate(10.0, "-", 4.0).unwrap(), 6.0);
    }

    #[test]
    fn test_multiplication() {
        assert_eq!(calculate(6.0, "*", 7.0).unwrap(), 42.0);
    }

    #[test]
    fn test_division() {
        assert_eq!(calculate(20.0, "/", 4.0).unwrap(), 5.0);
    }

    #[test]
    fn test_division_by_zero() {
        assert!(calculate(10.0, "/", 0.0).is_err());
    }

    #[test]
    fn test_modulo() {
        assert_eq!(calculate(10.0, "%", 3.0).unwrap(), 1.0);
    }

    #[test]
    fn test_power() {
        assert_eq!(calculate(2.0, "^", 3.0).unwrap(), 8.0);
    }

    #[test]
    fn test_invalid_operator() {
        assert!(calculate(5.0, "&", 3.0).is_err());
    }
}
