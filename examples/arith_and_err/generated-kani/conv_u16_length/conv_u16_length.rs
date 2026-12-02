use std::env;
use std::io::{self, Write};

pub fn conv_u16_length(value: i32, mode: u8) -> Option<u16> {
    // Guard: Check value range
    if value < -99 || value > 99 {
        return None;
    }
    
    // Guard: Check mode
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Mode 0 computation
    if mode == 0 {
        let abs_val = value.unsigned_abs();
        let length = 50u32 + abs_val;
        u16::try_from(length).ok()
    } else {
        // Mode 1 returns None as per contract
        None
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
    let value = parse_integer(value_str, -99, 99);
    if value.is_none() {
        println!("invalid");
        return;
    }
    let value = value.unwrap();
    
    // Parse mode
    let mode_str = &args[2];
    let mode = parse_integer(mode_str, 0, 1);
    if mode.is_none() {
        println!("invalid");
        return;
    }
    let mode = mode.unwrap() as u8;
    
    // Call helper function
    match conv_u16_length(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("invalid conversion"),
    }
}

fn parse_integer(s: &str, min: i32, max: i32) -> Option<i32> {
    // Check for empty string
    if s.is_empty() {
        return None;
    }
    
    // Check if the first character is a sign
    let (sign, body) = if s.starts_with('+') || s.starts_with('-') {
        let chars: Vec<char> = s.chars().collect();
        if chars.len() < 2 {
            return None; // Just a sign without digits
        }
        (chars[0], &s[1..])
    } else {
        ('+', s)
    };
    
    // Check that all remaining characters are digits
    if !body.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    
    // Parse the integer
    let parsed = match sign {
        '+' => i32::from_str_radix(body, 10),
        '-' => {
            // Handle negative numbers carefully to avoid overflow issues
            if body == "0" {
                Ok(0)
            } else {
                match i32::from_str_radix(body, 10) {
                    Ok(val) => Ok(-val),
                    Err(_) => return None,
                }
            }
        }
        _ => i32::from_str_radix(s, 10),
    };
    
    match parsed {
        Ok(val) if val >= min && val <= max => Some(val),
        _ => None,
    }
}
