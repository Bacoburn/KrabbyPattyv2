use std::env;
use std::process;

pub fn dangling_out_parameter(value: i32, mode: u8) -> Option<i32> {
    // Check value range
    if value < -99 || value > 99 {
        return None;
    }
    
    // Check mode range
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Compute sum of array [value, value + 1]
    let sum = value + (value + 1);
    Some(sum)
}

fn parse_i32_clamped(text: &str, min: i32, max: i32) -> Option<i32> {
    // Check if the string represents a valid integer with no whitespace
    if text.is_empty() {
        return None;
    }
    
    // Try to parse as i64 first to handle potential overflow cases
    let parsed = text.parse::<i64>();
    
    match parsed {
        Ok(val) => {
            // Check if value is within range
            if val >= min as i64 && val <= max as i64 {
                Some(val as i32)
            } else {
                None
            }
        }
        Err(_) => None,
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check exactly 3 arguments (program name + 2 values)
    if args.len() != 3 {
        println!("invalid");
        process::exit(0);
    }
    
    let value_str = &args[1];
    let mode_str = &args[2];
    
    // Parse the value
    let value = parse_i32_clamped(value_str, -99, 99);
    let value = match value {
        Some(v) => v,
        None => {
            println!("invalid");
            process::exit(0);
        }
    };
    
    // Parse the mode
    let mode_raw = parse_i32_clamped(mode_str, 0, 1);
    let mode = match mode_raw {
        Some(m) => m as u8,
        None => {
            println!("invalid");
            process::exit(0);
        }
    };
    
    // Call the function
    let result = dangling_out_parameter(value, mode);
    
    // Output the result
    match result {
        Some(v) => println!("{}", v),
        None => println!("invalid"),
    }
}
