use std::env;
use std::process;

pub fn fmt_pointer_value(value: i32, mode: u8) -> Option<i32> {
    // Check value bounds
    if value < -99 || value > 99 {
        return None;
    }
    
    // Check mode validity
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Return value - 5 for both modes
    Some(value - 5)
}

fn parse_arg(text: &str, minimum: i32, maximum: i32) -> Option<i32> {
    // Check if string is empty
    if text.is_empty() {
        return None;
    }
    
    // Check first character
    let first_char = text.chars().next().unwrap();
    if first_char != '+' && first_char != '-' && !first_char.is_ascii_digit() {
        return None;
    }
    
    // Parse the number
    let parsed = match first_char {
        '+' | '-' => {
            // For strings starting with + or -, parse the rest
            if text.len() == 1 {
                return None; // Just a sign, no digits
            }
            let digits = &text[1..];
            if !digits.chars().all(|c| c.is_ascii_digit()) {
                return None;
            }
            let mut num = digits.parse::<i32>().ok()?;
            if first_char == '-' {
                num = -num;
            }
            num
        }
        _ => {
            // String starts with digit, parse whole string
            text.parse::<i32>().ok()?
        }
    };
    
    // Check bounds
    if parsed < minimum || parsed > maximum {
        return None;
    }
    
    Some(parsed)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check argument count
    if args.len() != 3 {
        println!("invalid");
        process::exit(0);
    }
    
    // Parse value and mode
    let value = match parse_arg(&args[1], -99, 99) {
        Some(v) => v,
        None => {
            println!("invalid");
            process::exit(0);
        }
    };
    
    let mode = match parse_arg(&args[2], 0, 1) {
        Some(m) => m as u8,
        None => {
            println!("invalid");
            process::exit(0);
        }
    };
    
    // Call the helper function
    match fmt_pointer_value(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("invalid"),
    }
}
