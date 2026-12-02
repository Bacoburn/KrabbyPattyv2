use std::env;
use std::io::{self, Write};

pub fn str_search_unterminated(value: i32, mode: u8) -> Option<i32> {
    // Reject values outside the specified range
    if value < -99 || value > 99 {
        return None;
    }
    
    // Reject modes other than 0 or 1
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Construct the byte buffer based on mode
    let mut token = [b'A', b'B', 0, b'X'];
    if mode == 0 {
        token[1] = b':';
        token[3] = 0;
    } else {
        token[1] = b'B';
        token[3] = b'X';
    }
    
    // Calculate the digit byte
    let digit = (value.abs() % 10) as u8 + b'0';
    token[2] = digit;
    
    // Search for the colon separator
    match token.iter().position(|&b| b == b':') {
        Some(index) => Some(index as i32),
        None => None,
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check for exactly two arguments (excluding program name)
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    // Parse the first argument as i32
    let value = match args[1].parse::<i32>() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Parse the second argument as u8
    let mode = match args[2].parse::<u8>() {
        Ok(m) => m,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Validate value range
    if value < -99 || value > 99 {
        println!("invalid");
        return;
    }
    
    // Validate mode range
    if mode != 0 && mode != 1 {
        println!("invalid");
        return;
    }
    
    // Call the helper function
    match str_search_unterminated(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("invalid"),
    }
}
