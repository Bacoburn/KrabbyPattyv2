use std::env;
use std::io::{self, Write};

pub fn dangling_callback_config(value: i32, mode: u8) -> Option<i32> {
    // Validate bounds as per contract
    if value < -99 || value > 99 {
        return None;
    }
    if mode != 0 && mode != 1 {
        return None;
    }

    // Computation
    // Mode 0: uses stable config (offset 5).
    // Mode 1: originally used dangling config from make_task (undefined).
    // Repaired: We ensure safe behavior. The offset is consistently 5.
    
    let offset = 5;
    
    // Check for overflow before adding? 
    // value is in [-99, 99]. 99 + 5 = 104. i32 max is ~2B. No overflow possible.
    Some(value + offset)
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
    
    // Validate value range
    if value < -99 || value > 99 {
        println!("invalid");
        return;
    }
    
    // Parse mode
    let mode_str = &args[2];
    let mode_raw: i32 = match mode_str.parse() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Validate mode range
    if mode_raw < 0 || mode_raw > 1 {
        println!("invalid");
        return;
    }
    let mode: u8 = mode_raw as u8;
    
    // Call helper function
    let result = dangling_callback_config(value, mode);
    
    // Output result
    match result {
        Some(v) => println!("{}", v),
        None => println!("invalid"),
    }
}
