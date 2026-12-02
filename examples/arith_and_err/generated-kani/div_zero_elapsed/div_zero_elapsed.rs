use std::env;
use std::io::{self, Write};

pub fn div_zero_elapsed(value: i32, mode: u8) -> Option<i32> {
    // Guard: value must be within [-99, 99]
    if value < -99 || value > 99 {
        return None;
    }
    
    // Guard: mode must be 0 or 1
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Mode 0: compute (2 * value) / 4
    if mode == 0 {
        let start = 10i32;
        let end = 14i32;
        let elapsed = end - start; // This is 4
        return (2i32 * value).checked_div(elapsed);
    }
    
    // Mode 1: return None to avoid division by zero
    None
}

fn parse_i32(s: &str) -> Result<i32, ()> {
    // Check for empty string
    if s.is_empty() {
        return Err(());
    }
    
    let (sign, digits) = if s.starts_with('+') || s.starts_with('-') {
        if s.len() < 2 {
            return Err(());
        }
        let sign_char = s.chars().next().unwrap();
        let digits = &s[1..];
        (if sign_char == '-' { -1 } else { 1 }, digits)
    } else {
        (1, s)
    };
    
    // Check that all remaining characters are digits
    if !digits.chars().all(|c| c.is_ascii_digit()) {
        return Err(());
    }
    
    // Convert to i32
    let mut result = 0i32;
    for digit_char in digits.chars() {
        result = result
            .checked_mul(10)
            .and_then(|r| r.checked_add((digit_char as u8 - b'0') as i32))
            .ok_or(())?;
    }
    
    Ok(result * sign)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check argument count
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    // Parse VALUE
    let value = match parse_i32(&args[1]) {
        Ok(v) => v,
        Err(()) => {
            println!("invalid");
            return;
        }
    };
    
    // Parse MODE
    let mode = match args[2].as_str() {
        "0" => 0u8,
        "1" => 1u8,
        _ => {
            println!("invalid");
            return;
        }
    };
    
    // Call helper function
    match div_zero_elapsed(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("division error"),
    }
}
