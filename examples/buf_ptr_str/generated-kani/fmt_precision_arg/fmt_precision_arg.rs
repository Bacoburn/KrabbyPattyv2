use std::env;
use std::process;

pub fn fmt_precision_arg(value: i32, mode: u8) -> Option<usize> {
    // Validate value range
    if value < -99 || value > 99 {
        return None;
    }
    
    // Validate mode
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Calculate length
    let abs_value = value.abs() as u32;
    let length = (abs_value % 5) as usize;
    
    Some(length)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check for exactly two arguments (excluding program name)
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
    
    // Parse the mode argument
    let mode_str = &args[2];
    let mode: u8 = match mode_str.parse::<u8>() {
        Ok(m) => {
            if m > 1 {
                println!("invalid");
                return;
            }
            m
        }
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Call the helper function
    let result = fmt_precision_arg(value, mode);
    
    match result {
        Some(length) => {
            // Print the prefix of "rust" with the calculated length
            let prefix = &"rust"[..length];
            println!("{}", prefix);
        }
        None => {
            println!("invalid");
        }
    }
}
