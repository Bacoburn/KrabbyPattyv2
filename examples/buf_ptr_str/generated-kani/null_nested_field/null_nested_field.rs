use std::env;
use std::process;

pub fn null_nested_field(value: i32, mode: u8) -> Option<i32> {
    // Validate value is within range [-99, 99]
    if value < -99 || value > 99 {
        return None;
    }
    
    // Validate mode is either 0 or 1
    if mode > 1 {
        return None;
    }
    
    // Mode 0: Apply adjustment of -4
    if mode == 0 {
        Some(value - 4)
    } else {
        // Mode 1: Return None (repaired UB)
        None
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check for exactly two arguments (excluding program name)
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    let value_str = &args[1];
    let mode_str = &args[2];
    
    // Parse the value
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
    
    // Parse the mode
    let mode: u8 = match mode_str.parse::<i32>() {
        Ok(m) => {
            // Check if mode is within range [0, 1]
            if m < 0 || m > 1 {
                println!("invalid");
                return;
            }
            m as u8
        },
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Compute result using the helper function
    match null_nested_field(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("invalid"),
    }
}
