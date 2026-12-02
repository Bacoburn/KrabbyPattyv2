use std::env;
use std::io::{self, Write};

pub fn str_copy_unterminated(value: i32, mode: u8) -> Option<i32> {
    // Validate value range
    if value < -99 || value > 99 {
        return None;
    }
    
    // Validate mode
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Compute the leading digit
    let abs_value = value.unsigned_abs();
    let digit = (abs_value % 10) as u8;
    
    // Both modes copy the same three bytes and return the first digit
    Some(digit as i32)
}

fn parse_i32(s: &str, min: i32, max: i32) -> Option<i32> {
    if s.is_empty() {
        return None;
    }
    
    let (sign, digits) = if s.starts_with('+') || s.starts_with('-') {
        let sign_char = s.chars().next().unwrap();
        let rest = &s[1..];
        if rest.is_empty() {
            return None;
        }
        (if sign_char == '-' { -1 } else { 1 }, rest)
    } else {
        (1, s)
    };
    
    // Check that all characters are digits
    if !digits.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    
    // Parse the number
    let num = digits.parse::<i64>().ok()?;
    
    // Apply sign
    let result = num * sign as i64;
    
    // Check bounds
    if result < min as i64 || result > max as i64 {
        return None;
    }
    
    Some(result as i32)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check argument count
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    // Parse value and mode
    let value = match parse_i32(&args[1], -99, 99) {
        Some(v) => v,
        None => {
            println!("invalid");
            return;
        }
    };
    
    let mode = match parse_i32(&args[2], 0, 1) {
        Some(m) => m as u8,
        None => {
            println!("invalid");
            return;
        }
    };
    
    // Call the helper function
    match str_copy_unterminated(value, mode) {
        Some(result) => {
            println!("{}", result);
        }
        None => {
            println!("invalid");
        }
    }
}
