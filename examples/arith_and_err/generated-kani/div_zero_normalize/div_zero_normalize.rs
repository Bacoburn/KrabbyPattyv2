use std::env;
use std::io::{self, Write};

pub fn div_zero_normalize(value: i32, mode: u8) -> Option<i32> {
    // Guard check 1: Value range
    if value < -99 || value > 99 {
        return None;
    }
    
    // Guard check 2: Mode validity
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Mode 1 returns None (repair for undefined behavior)
    if mode == 1 {
        return None;
    }
    
    // Mode 0 computation
    let numerator = 6_i32.checked_mul(value)?;
    let denominator = value.abs() + 1;
    let result = numerator.checked_div(denominator)?;
    
    Some(result)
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
    if value_str.is_empty() || 
       (!value_str.starts_with('+') && !value_str.starts_with('-') && 
        !value_str.chars().next().unwrap().is_ascii_digit()) {
        println!("invalid");
        return;
    }
    
    let value: i32 = match value_str.parse() {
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
    if mode_str.is_empty() || 
       (!mode_str.starts_with('+') && !mode_str.starts_with('-') && 
        !mode_str.chars().next().unwrap().is_ascii_digit()) {
        println!("invalid");
        return;
    }
    
    let mode: u8 = match mode_str.parse::<u32>() {
        Ok(m) => {
            if m > 1 {
                println!("invalid");
                return;
            }
            m as u8
        },
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Call helper function
    match div_zero_normalize(value, mode) {
        Some(result) => println!("{}", result),
        None => {
            // Check if this is a valid input that resulted in None due to mode 1
            if mode == 1 {
                println!("division error");
            } else {
                // This shouldn't happen with our validation above, but just in case
                println!("invalid");
            }
        }
    }
}
