use std::env;
use std::io::{self, Write};

pub fn fmt_promoted_byte(value: i32, mode: u8) -> Option<u8> {
    // Validate value range
    if value < -99 || value > 99 {
        return None;
    }
    
    // Validate mode
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Compute the result
    let abs_value = value.unsigned_abs();
    let rem = abs_value % 26u32;
    let base = b'A';
    let byte = base + rem as u8;
    
    Some(byte)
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
    let value = match i32::from_str_radix(value_str, 10) {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Parse mode
    let mode_str = &args[2];
    let mode = match u8::from_str_radix(mode_str, 10) {
        Ok(m) => m,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Validate mode range
    if mode > 1 {
        println!("invalid");
        return;
    }
    
    // Call helper function
    let result = fmt_promoted_byte(value, mode);
    
    match result {
        None => {
            println!("invalid");
        }
        Some(byte) => {
            let ch = char::from(byte);
            println!("{}", ch);
        }
    }
}
