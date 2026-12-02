use std::env;
use std::io::{self, Write};

pub fn null_optional_write(value: i32, mode: u8) -> Option<i32> {
    // Reject values outside [-99, 99]
    if value < -99 || value > 99 {
        return None;
    }
    
    // Reject modes other than 0 or 1
    if mode > 1 {
        return None;
    }
    
    match mode {
        0 => {
            // Mode 0: store and return value + 8
            Some(value + 8)
        },
        1 => {
            // Mode 1: no destination, return None
            None
        },
        _ => unreachable!(), // We already checked that mode is 0 or 1
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check exactly 3 arguments (program name + 2 values)
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    // Parse the value
    let value_str = &args[1];
    let value: i32 = match value_str.parse::<i64>() {
        Ok(v) => {
            // Check if it's within range [-99, 99]
            if v < -99 || v > 99 {
                println!("invalid");
                return;
            }
            v as i32
        },
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Parse the mode
    let mode_str = &args[2];
    let mode: u8 = match mode_str.parse::<u64>() {
        Ok(v) => {
            // Check if it's within range [0, 1]
            if v > 1 {
                println!("invalid");
                return;
            }
            v as u8
        },
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Call the helper function
    let result = null_optional_write(value, mode);
    
    match result {
        Some(val) => {
            println!("{}", val);
        },
        None => {
            println!("invalid");
        }
    }
}
