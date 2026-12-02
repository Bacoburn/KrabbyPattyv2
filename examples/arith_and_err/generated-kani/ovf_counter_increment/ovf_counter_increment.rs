use std::io::{self, Write};

/// Public entry point for verification and CLI usage.
pub fn ovf_counter_increment(value: i32, mode: u8) -> Option<i32> {
    // Apply guards before computing result
    if value < -99 || value > 99 {
        return None;
    }
    
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Mode 0: return Some(value.abs() + 1)
    if mode == 0 {
        let abs_value = value.abs();
        // Use checked_add as per contract instruction
        return abs_value.checked_add(1);
    }
    
    // Mode 1: return None (repair for undefined behavior)
    None
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    
    // Check argument count
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    // Parse value
    let value_str = &args[1];
    let value: i32 = match value_str.parse::<i32>() {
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
    let mode_i32: i32 = match mode_str.parse::<i32>() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Validate mode range
    if mode_i32 < 0 || mode_i32 > 1 {
        println!("invalid");
        return;
    }
    
    let mode = mode_i32 as u8;
    
    // Call the helper function
    let result = ovf_counter_increment(value, mode);
    
    // Output result
    match result {
        Some(n) => println!("{}", n),
        None => println!("overflow"),
    }
}
