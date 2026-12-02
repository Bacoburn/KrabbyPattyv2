use std::env;

pub fn double_free_error_path(value: i32, mode: u8) -> Option<i32> {
    // Validate input ranges as per contract
    if value < -99 || value > 99 {
        return None;
    }
    
    match mode {
        0 => {
            // Mode 0: return the input plus 6
            // Use checked addition to prevent overflow
            value.checked_add(6)
        }
        1 => {
            // Mode 1: represent failed operation by returning None
            None
        }
        _ => {
            // Invalid mode
            None
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check if we have exactly 2 arguments (excluding program name)
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    // Parse the value argument
    let value: i32 = match args[1].parse::<i32>() {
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
    let mode: u8 = match args[2].parse::<u8>() {
        Ok(m) => m,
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
    
    // Call the function
    let result = double_free_error_path(value, mode);
    
    // Print the result
    match result {
        Some(val) => println!("{}", val),
        None => println!("invalid"),
    }
}
