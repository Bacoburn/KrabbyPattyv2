use std::env;
use std::process::exit;

pub fn div_zero_average(value: i32, mode: u8) -> Option<i32> {
    // Validate inputs per contract
    if !(-99..=99).contains(&value) {
        return None;
    }
    if mode != 0 && mode != 1 {
        return None;
    }

    // Execute logic based on mode
    match mode {
        0 => {
            // Mode 0: (value + 5) / 3
            let total = value.checked_add(5)?;
            
            // Use checked_div as required by contract
            total.checked_div(3)
        }
        1 => {
            // Mode 1: Repair for undefined behavior (div by zero in C)
            None
        }
        _ => {
            // Should be unreachable due to early check, but for exhaustiveness:
            None
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check argument count
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    // Parse value
    let value_str = &args[1];
    let value: i32 = match value_str.parse::<i32>() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Check value range
    if value < -99 || value > 99 {
        println!("invalid");
        return;
    }
    
    // Parse mode
    let mode_str = &args[2];
    let mode: u8 = match mode_str.parse::<u8>() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Check mode range
    if mode != 0 && mode != 1 {
        println!("invalid");
        return;
    }
    
    // Call the helper function
    match div_zero_average(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("division error"),
    }
}
