use std::env;
use std::io::{self, Write};

pub fn str_compare_unterminated(value: i32, mode: u8) -> Option<i32> {
    // Validate input ranges
    if value < -99 || value > 99 {
        return None;
    }
    if mode != 0 && mode != 1 {
        return None;
    }

    // Mode 0: tag is "ID" followed by null terminator, key is "ID" + digit + null
    // Since tag is shorter and ends with null while key has a digit at position 2,
    // strcmp will return non-zero (they don't match) so we return 0
    if mode == 0 {
        return Some(0);
    }

    // Mode 1: tag is "ID" + digit without null terminator, key is "ID" + digit + null
    // In this repaired version, we compare the payload bytes (first 3 bytes)
    // Since they're identical by construction, we return the original value
    Some(value)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check argument count
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    // Parse first argument as i32
    let value = match args[1].parse::<i32>() {
        Ok(v) => v,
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
    
    // Parse second argument as u8
    let mode = match args[2].parse::<u8>() {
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
    
    // Call the helper function
    match str_compare_unterminated(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("invalid"),
    }
}
