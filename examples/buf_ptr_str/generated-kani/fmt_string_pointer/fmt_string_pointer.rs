use std::env;
use std::process;

pub fn fmt_string_pointer(value: i32, mode: u8) -> Option<bool> {
    // Check value range
    if value < -99 || value > 99 {
        return None;
    }
    
    // Check mode
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Return the result of the comparison
    Some(value < 0)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check number of arguments
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    // Parse first argument as value
    let value: i32 = match args[1].parse::<i32>() {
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
    
    // Parse second argument as mode
    let mode: u8 = match args[2].parse::<u8>() {
        Ok(m) => {
            // Check if mode is valid (0 or 1)
            if m == 0 || m == 1 {
                m
            } else {
                println!("invalid");
                return;
            }
        },
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Call the helper function
    match fmt_string_pointer(value, mode) {
        None => println!("invalid"),
        Some(result) => {
            if result {
                println!("low");
            } else {
                println!("high");
            }
        }
    }
}
