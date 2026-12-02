use std::env;
use std::io::{self, Write};

pub fn oob_write_index(value: i32, mode: u8) -> Option<i32> {
    // Reject values outside -99..=99
    if value < -99 || value > 99 {
        return None;
    }
    
    // Reject modes other than 0 or 1
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Mode 1 intentionally returns None to repair undefined behavior
    if mode == 1 {
        return None;
    }
    
    // Mode 0: replace index 1 and return sum
    let mut readings = [2, 4, 6];
    let elem = readings.get_mut(1).unwrap();
    *elem = value;
    
    Some(readings.iter().sum())
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check for exactly two arguments
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    // Parse the first argument as value
    let value_str = &args[1];
    let value: i32 = match value_str.parse() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Parse the second argument as mode
    let mode_str = &args[2];
    let mode: u8 = match mode_str.parse() {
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
    
    // Validate mode range
    if mode != 0 && mode != 1 {
        println!("invalid");
        return;
    }
    
    // Call the helper function
    let result = oob_write_index(value, mode);
    
    match result {
        Some(val) => println!("{}", val),
        None => println!("invalid"),
    }
}
