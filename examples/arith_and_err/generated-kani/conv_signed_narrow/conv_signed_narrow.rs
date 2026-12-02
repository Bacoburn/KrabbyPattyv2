use std::io::{self, Write};

pub fn conv_signed_narrow(value: i32, mode: u8) -> Option<i16> {
    // Validate value range
    if value < -99 || value > 99 {
        return None;
    }
    
    // Validate mode
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Mode 1 returns None as per contract
    if mode == 1 {
        return None;
    }
    
    // Mode 0: perform the narrowing conversion
    i16::try_from(value).ok()
}

fn parse_arg(text: &str, minimum: i32, maximum: i32) -> Option<i32> {
    if text.is_empty() {
        return None;
    }

    // Check first character
    let (start_index, sign) = match text.chars().next() {
        Some('+') => (1, 1),
        Some('-') => (1, -1),
        Some(c) if c.is_ascii_digit() => (0, 1),
        _ => return None,
    };

    // Parse the rest of the digits
    let mut value: i64 = 0;
    for ch in text[start_index..].chars() {
        if !ch.is_ascii_digit() {
            return None;
        }
        value = value * 10 + (ch as i64 - '0' as i64);
    }

    // Apply sign
    value *= sign;

    // Check range
    if value < minimum.into() || value > maximum.into() {
        return None;
    }

    Some(value as i32)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    
    // Check argument count
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    // Parse value argument
    let value = match parse_arg(&args[1], -99, 99) {
        Some(v) => v,
        None => {
            println!("invalid");
            return;
        }
    };
    
    // Parse mode argument
    let mode = match parse_arg(&args[2], 0, 1) {
        Some(m) => m as u8,
        None => {
            println!("invalid");
            return;
        }
    };
    
    // Compute result using helper function
    match conv_signed_narrow(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("invalid conversion"),
    }
}
