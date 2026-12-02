use std::env;
use std::io::{self, Write};

pub fn fmt_dynamic_width(value: i32, mode: u8) -> Option<usize> {
    if value < -99 || value > 99 {
        return None;
    }
    if mode != 0 && mode != 1 {
        return None;
    }
    
    let abs_value = value.abs() as u32;
    let width = 1 + (abs_value % 6);
    Some(width as usize)
}

fn parse_signed_int(s: &str, min: i32, max: i32) -> Option<i32> {
    if s.is_empty() {
        return None;
    }
    
    // Check first character
    let first_char = s.chars().next().unwrap();
    if !matches!(first_char, '+' | '-' | '0'..='9') {
        return None;
    }
    
    // Check for spaces (no whitespace allowed)
    if s.contains(' ') {
        return None;
    }
    
    // Parse the integer
    match s.parse::<i32>() {
        Ok(val) => {
            if val >= min && val <= max {
                Some(val)
            } else {
                None
            }
        }
        Err(_) => None,
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    let value_str = &args[1];
    let mode_str = &args[2];
    
    let value = match parse_signed_int(value_str, -99, 99) {
        Some(v) => v,
        None => {
            println!("invalid");
            return;
        }
    };
    
    let mode = match parse_signed_int(mode_str, 0, 1) {
        Some(m) => m as u8,
        None => {
            println!("invalid");
            return;
        }
    };
    
    let width = fmt_dynamic_width(value, mode);
    
    if let Some(w) = width {
        println!("{:>width$}", "X", width = w);
    } else {
        println!("invalid");
    }
}
