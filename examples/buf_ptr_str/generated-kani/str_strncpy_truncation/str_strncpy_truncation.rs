use std::env;
use std::process;

pub fn str_strncpy_truncation(value: i32, mode: u8) -> Option<i32> {
    // Validate value is within range [-99, 99]
    if value < -99 || value > 99 {
        return None;
    }
    
    // Validate mode is either 0 or 1
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Compute result based on mode
    let offset = if mode == 0 { 2 } else { 3 };
    Some(value + offset)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check if we have exactly 3 arguments (program name + 2 values)
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    // Parse the first argument as i32
    let value: i32 = match args[1].parse::<i32>() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Parse the second argument as u8
    let mode: u8 = match args[2].parse::<u8>() {
        Ok(m) => m,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Call the helper function
    match str_strncpy_truncation(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("invalid"),
    }
}
