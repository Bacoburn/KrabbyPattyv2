use std::env;
use std::io::{self, Write};

pub fn double_free_batch_duplicates(value: i32, mode: u8) -> Option<i32> {
    // Validate mode
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Validate value range
    if value < -99 || value > 99 {
        return None;
    }
    
    // Compute result based on mode
    let result = match mode {
        0 => 2 * value + 1,
        1 => 2 * value,
        _ => unreachable!(),
    };
    
    Some(result)
}

fn parse_arg(text: &str, minimum: i32, maximum: i32) -> Option<i32> {
    // Check if string is empty
    if text.is_empty() {
        return None;
    }
    
    // Check first character
    let first_char = text.chars().next().unwrap();
    if first_char != '+' && first_char != '-' && (first_char < '0' || first_char > '9') {
        return None;
    }
    
    // Parse the integer
    let parsed: i64 = match text.parse() {
        Ok(val) => val,
        Err(_) => return None,
    };
    
    // Check range
    if parsed >= minimum as i64 && parsed <= maximum as i64 {
        Some(parsed as i32)
    } else {
        None
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check number of arguments
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    // Parse value and mode
    let value = match parse_arg(&args[1], -99, 99) {
        Some(val) => val,
        None => {
            println!("invalid");
            return;
        }
    };
    
    let mode = match parse_arg(&args[2], 0, 1) {
        Some(val) => val as u8,
        None => {
            println!("invalid");
            return;
        }
    };
    
    // Compute result
    match double_free_batch_duplicates(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("invalid"),
    }
}
