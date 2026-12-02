use std::env;
use std::process;

pub fn null_empty_list(value: i32, mode: u8) -> Option<i32> {
    // Validate value range
    if value < -99 || value > 99 {
        return None;
    }
    
    // Validate mode
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Mode 0 returns Some(value + 12)
    if mode == 0 {
        return Some(value + 12);
    }
    
    // Mode 1 (and any other non-zero mode) returns None
    // This prevents the null pointer dereference from the C code
    None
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
    let value: i32 = match value_str.parse::<i64>() {
        Ok(val) => {
            // Check if the value is within the valid range for i32
            if val < -99 || val > 99 {
                println!("invalid");
                process::exit(0);
            }
            val as i32
        },
        Err(_) => {
            println!("invalid");
            process::exit(0);
        }
    };
    
    // Parse mode
    let mode_str = &args[2];
    let mode: u8 = match mode_str.parse::<u8>() {
        Ok(val) => {
            if val > 1 {
                println!("invalid");
                process::exit(0);
            }
            val
        },
        Err(_) => {
            println!("invalid");
            process::exit(0);
        }
    };
    
    // Call the helper function
    let result = null_empty_list(value, mode);
    
    // Output result
    match result {
        Some(n) => println!("{}", n),
        None => println!("invalid"),
    }
}
