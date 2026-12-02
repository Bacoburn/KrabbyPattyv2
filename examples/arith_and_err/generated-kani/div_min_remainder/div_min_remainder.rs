use std::env;
use std::process;

pub fn div_min_remainder(value: i32, mode: u8) -> Option<i32> {
    // Contract validation
    if value < -99 || value > 99 {
        return None;
    }
    if mode != 0 && mode != 1 {
        return None;
    }

    match mode {
        0 => {
            // Mode 0: divide by -3
            value.checked_rem(-3)
        }
        1 => {
            // Mode 1: Repair UB (INT32_MIN % -1)
            // Always returns None per contract
            None
        }
        _ => None, // Should be covered above, but for exhaustiveness
    }
}

fn parse_arg(text: &str, minimum: i32, maximum: i32) -> Option<i32> {
    // Check if the first character is valid
    if text.is_empty() || 
       (!text.starts_with('+') && !text.starts_with('-') && 
        !text.chars().next().unwrap().is_ascii_digit()) {
        return None;
    }

    // Parse as i64 to handle potential overflow
    let value = match text.parse::<i64>() {
        Ok(v) => v,
        Err(_) => return None,
    };

    // Check if the value is within range
    if value < minimum.into() || value > maximum.into() {
        return None;
    }

    Some(value as i32)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check argument count
    if args.len() != 3 {
        println!("invalid");
        process::exit(0);
    }
    
    // Parse value
    let value = match parse_arg(&args[1], -99, 99) {
        Some(v) => v,
        None => {
            println!("invalid");
            process::exit(0);
        }
    };
    
    // Parse mode
    let mode = match parse_arg(&args[2], 0, 1) {
        Some(m) => m as u8,
        None => {
            println!("invalid");
            process::exit(0);
        }
    };
    
    // Call the helper function
    let result = div_min_remainder(value, mode);
    
    // Output based on result
    match result {
        Some(n) => println!("{}", n),
        None => println!("division error"),
    }
}
