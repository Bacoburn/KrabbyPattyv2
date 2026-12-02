use std::env;
use std::io::{self, Write};

pub fn div_zero_bucket_width(value: i32, mode: u8) -> Option<i32> {
    // Guard clause 1: value must be within -99..=99
    if value < -99 || value > 99 {
        return None;
    }
    
    // Guard clause 2: mode must be 0 or 1
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Mode 1 returns None (repair for undefined behavior)
    if mode == 1 {
        return None;
    }
    
    // Mode 0 computation
    let span: i32 = 192;
    let bucket_width: i32 = span / 64; // This is always 3
    
    // Calculate absolute value safely (since value is in range -99..=99)
    let abs_val = value.abs();
    
    // Use checked_div as required by contract
    abs_val.checked_div(bucket_width)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check argument count
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    // Parse VALUE
    let value_str = &args[1];
    let value = parse_i32(value_str);
    if value.is_none() {
        println!("invalid");
        return;
    }
    let value = value.unwrap();
    
    // Parse MODE
    let mode_str = &args[2];
    let mode = parse_u8(mode_str);
    if mode.is_none() {
        println!("invalid");
        return;
    }
    let mode = mode.unwrap();
    
    // Validate mode range
    if mode > 1 {
        println!("invalid");
        return;
    }
    
    // Call helper function
    let result = div_zero_bucket_width(value, mode);
    
    // Output result
    match result {
        Some(v) => println!("{}", v),
        None => println!("division error"),
    }
}

fn parse_i32(s: &str) -> Option<i32> {
    if s.is_empty() {
        return None;
    }
    
    let mut chars = s.chars().peekable();
    let start = if chars.peek() == Some(&'+') || chars.peek() == Some(&'-') {
        chars.next(); // consume the sign
        1
    } else {
        0
    };
    
    // Check that we have at least one digit after optional sign
    if start == 0 && !chars.clone().any(|c| c.is_ascii_digit()) {
        return None;
    }
    
    // Check all remaining characters are digits
    if !chars.all(|c| c.is_ascii_digit()) {
        return None;
    }
    
    // Parse the number
    s.parse::<i32>().ok()
}

fn parse_u8(s: &str) -> Option<u8> {
    if s.is_empty() {
        return None;
    }
    
    let mut chars = s.chars().peekable();
    let start = if chars.peek() == Some(&'+') || chars.peek() == Some(&'-') {
        chars.next(); // consume the sign
        1
    } else {
        0
    };
    
    // Check that we have at least one digit after optional sign
    if start == 0 && !chars.clone().any(|c| c.is_ascii_digit()) {
        return None;
    }
    
    // Check all remaining characters are digits
    if !chars.all(|c| c.is_ascii_digit()) {
        return None;
    }
    
    // Parse the number and check range
    s.parse::<u8>().ok()
}
