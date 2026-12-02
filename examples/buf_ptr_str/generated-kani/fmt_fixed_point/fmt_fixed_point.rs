use std::env;
use std::io::{self, Write};

pub fn fmt_fixed_point(value: i32, mode: u8) -> Option<i32> {
    // Validate input ranges
    if value < -99 || value > 99 {
        return None;
    }
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Calculate hundredths representation: value * 25
    // This is equivalent to (value * 100) / 4
    Some(value * 25)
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
    if mode > 1 {
        println!("invalid");
        return;
    }
    
    // Call helper function
    let result = fmt_fixed_point(value, mode);
    
    // Handle None case (shouldn't happen with above validation, but for contract compliance)
    let hundredths = match result {
        Some(h) => h,
        None => {
            println!("invalid");
            return;
        }
    };
    
    // Convert to f64 and print with exactly 2 decimal places
    let reading = hundredths as f64 / 100.0;
    println!("{:.2}", reading);
}
