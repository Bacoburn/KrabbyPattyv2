use std::env;
use std::io::{self, Write};

pub fn str_exact_fill(value: i32, mode: u8) -> Option<i32> {
    // Validate value range
    if value < -99 || value > 99 {
        return None;
    }
    
    // Validate mode
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Compute the digit
    let abs_val = value.unsigned_abs();
    let digit = (abs_val % 10) as u8;
    let char_code = b'0' + digit;
    
    // Mode 0: Fill 3 bytes, mode 1: Fill 4 bytes
    match mode {
        0 => Some(3),
        1 => Some(4),
        _ => None, // This line should never be reached due to above validation
    }
}

fn parse_i32(text: &str, min: i32, max: i32) -> Option<i32> {
    text.parse::<i32>().ok().filter(|&val| val >= min && val <= max)
}

fn parse_u8(text: &str, min: u8, max: u8) -> Option<u8> {
    text.parse::<u8>().ok().filter(|&val| val >= min && val <= max)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    let value = match parse_i32(&args[1], -99, 99) {
        Some(v) => v,
        None => {
            println!("invalid");
            return;
        }
    };
    
    let mode = match parse_u8(&args[2], 0, 1) {
        Some(m) => m,
        None => {
            println!("invalid");
            return;
        }
    };
    
    match str_exact_fill(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("invalid"),
    }
}
