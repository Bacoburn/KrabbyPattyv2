use std::env;
use std::io::{self, Write};

pub fn dangling_block_value(value: i32, mode: u8) -> Option<i32> {
    // Validate input ranges
    if value < -99 || value > 99 {
        return None;
    }
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Mode 0 returns the input value
    if mode == 0 {
        Some(value)
    } else {
        // Mode 1 returns the adjusted value (input minus 2)
        // This is the repaired behavior as specified in the contract
        Some(value - 2)
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check argument count
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    // Parse the first argument as i32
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
    
    // Parse the second argument as u8
    let mode_str = &args[2];
    let mode: u8 = match mode_str.parse::<u8>() {
        Ok(m) => m,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Validate mode range
    if mode != 0 && mode != 1 {
        println!("invalid");
        return;
    }
    
    // Call the function and print result
    match dangling_block_value(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("invalid"),
    }
}
