use std::env;
use std::io::{self, Write};

pub fn ovf_mul_quantity(value: i32, mode: u8) -> Option<i32> {
    // Check value range
    if value < -99 || value > 99 {
        return None;
    }
    
    // Check mode
    if mode != 0 && mode != 1 {
        return None;
    }
    
    match mode {
        0 => {
            // Mode 0: return value * 25
            value.checked_mul(25)
        }
        1 => {
            // Mode 1: return None (repair of undefined behavior)
            None
        }
        _ => unreachable!(), // We've already checked that mode is 0 or 1
    }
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
    let value: i32 = match value_str.parse() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Check value range
    if value < -99 || value > 99 {
        println!("invalid");
        return;
    }
    
    // Parse mode
    let mode_str = &args[2];
    let mode: u8 = match mode_str.parse() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Check mode range
    if mode != 0 && mode != 1 {
        println!("invalid");
        return;
    }
    
    // Call helper function
    let result = ovf_mul_quantity(value, mode);
    
    // Print result
    match result {
        Some(v) => println!("{}", v),
        None => println!("overflow"),
    }
}
