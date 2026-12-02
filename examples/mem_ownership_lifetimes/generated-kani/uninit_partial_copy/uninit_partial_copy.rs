use std::env;
use std::process;

pub fn uninit_partial_copy(value: i32, mode: u8) -> Option<i32> {
    // Validate value range
    if value < -99 || value > 99 {
        return None;
    }
    
    // Validate mode
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Mode 0: return value - 9
    if mode == 0 {
        Some(value - 9)
    } else {
        // Mode 1: repaired undefined behavior returns None
        None
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check argument count
    if args.len() != 3 {
        println!("invalid");
        process::exit(0);
    }
    
    // Parse value
    let value_str = &args[1];
    let value: i32 = match value_str.parse::<i32>() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            process::exit(0);
        }
    };
    
    // Validate value range
    if value < -99 || value > 99 {
        println!("invalid");
        process::exit(0);
    }
    
    // Parse mode
    let mode_str = &args[2];
    let mode: u8 = match mode_str.parse::<u8>() {
        Ok(m) => m,
        Err(_) => {
            println!("invalid");
            process::exit(0);
        }
    };
    
    // Validate mode range
    if mode != 0 && mode != 1 {
        println!("invalid");
        process::exit(0);
    }
    
    // Call helper function
    let result = uninit_partial_copy(value, mode);
    
    // Output result
    match result {
        Some(v) => println!("{}", v),
        None => println!("invalid"),
    }
}
