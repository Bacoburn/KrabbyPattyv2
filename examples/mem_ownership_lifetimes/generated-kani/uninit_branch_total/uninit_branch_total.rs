use std::env;
use std::process;

pub fn uninit_branch_total(value: i32, mode: u8) -> Option<i32> {
    // Check if the value is within the valid range [-99, 99]
    if value < -99 || value > 99 {
        return None;
    }
    
    // Check if the mode is valid (0 or 1)
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Mode 0: compute the total
    if mode == 0 {
        let total = value + 8;
        Some(total)
    } else {
        // Mode 1: explicitly return None to avoid undefined behavior
        None
    }
}

fn parse_integer(text: &str) -> Option<i32> {
    // Check if the string starts with a valid character (+, -, or digit)
    if text.is_empty() || !text.chars().next().unwrap().is_ascii_digit() && 
       text.chars().next().unwrap() != '+' && text.chars().next().unwrap() != '-' {
        return None;
    }
    
    // Parse the integer
    match text.parse::<i32>() {
        Ok(v) => Some(v),
        Err(_) => None,
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check if we have exactly 3 arguments (program name, value, mode)
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    // Parse the value
    let value_str = &args[1];
    let value = match parse_integer(value_str) {
        Some(v) => v,
        None => {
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
    let mode_str = &args[2];
    let mode = match mode_str.parse::<u8>() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Check if mode is valid (0 or 1)
    if mode != 0 && mode != 1 {
        println!("invalid");
        return;
    }
    
    // Call the function
    let result = uninit_branch_total(value, mode);
    
    // Print the result
    match result {
        Some(v) => println!("{}", v),
        None => println!("invalid"),
    }
}
