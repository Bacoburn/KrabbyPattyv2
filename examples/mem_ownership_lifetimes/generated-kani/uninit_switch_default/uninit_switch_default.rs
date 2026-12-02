use std::env;
use std::io::{self, Write};

pub fn uninit_switch_default(value: i32, mode: u8) -> Option<i32> {
    // Contract-required validation
    if !(-99..=99).contains(&value) {
        return None;
    }
    
    // Mode validation and computation
    match mode {
        0 => Some(value + 14),
        1 => None, // Repair C's undefined behavior
        _ => None, // Invalid modes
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
    let value: i32 = match args[1].parse::<i32>() {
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
    let mode: u8 = match args[2].parse::<u8>() {
        Ok(m) => m,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Validate mode
    if mode != 0 && mode != 1 {
        println!("invalid");
        return;
    }
    
    // Compute and output result
    let result = uninit_switch_default(value, mode);
    
    match result {
        Some(v) => println!("{v}"),
        None => println!("invalid"),
    }
}
