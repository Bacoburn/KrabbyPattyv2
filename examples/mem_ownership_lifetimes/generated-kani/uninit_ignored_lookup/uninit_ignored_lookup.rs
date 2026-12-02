use std::env;
use std::process;

pub fn uninit_ignored_lookup(value: i32, mode: u8) -> Option<i32> {
    // Check if value is within the valid range [-99, 99]
    if value < -99 || value > 99 {
        return None;
    }
    
    // Check if mode is within the valid range [0, 1]
    if mode > 1 {
        return None;
    }
    
    // Mode 0: find the value and return twice the input
    if mode == 0 {
        Some(value * 2)
    } else {
        // Mode 1: miss and return None (repaired undefined behavior)
        None
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check if we have exactly 3 arguments (program name + 2 values)
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    // Parse the value argument
    let value_str = &args[1];
    let value: i32 = match value_str.parse::<i32>() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Check if value is within range [-99, 99]
    if value < -99 || value > 99 {
        println!("invalid");
        return;
    }
    
    // Parse the mode argument
    let mode_str = &args[2];
    let mode: u8 = match mode_str.parse::<u8>() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Check if mode is within range [0, 1]
    if mode > 1 {
        println!("invalid");
        return;
    }
    
    // Call the lookup function
    let result = uninit_ignored_lookup(value, mode);
    
    // Print the result or "invalid"
    match result {
        Some(v) => println!("{}", v),
        None => println!("invalid"),
    }
}
