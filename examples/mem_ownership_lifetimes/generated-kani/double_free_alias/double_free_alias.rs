use std::env;
use std::io::{self, Write};

pub fn double_free_alias(value: i32, mode: u8) -> Option<i32> {
    // Check if value is in valid range [-99, 99]
    if value < -99 || value > 99 {
        return None;
    }
    
    // Check if mode is valid (0 or 1)
    if mode > 1 {
        return None;
    }
    
    // Allocate memory on heap
    let box_val = Box::new(value + 10);
    
    // Create an alias reference (borrow)
    let alias_ref: &i32 = &box_val;
    
    // Read result
    let result = *alias_ref;
    
    // Release allocation
    drop(box_val);
    
    Some(result)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check if we have exactly 3 arguments (program name + 2 values)
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    // Parse the first argument as value
    let value_str = &args[1];
    let value: i32 = match value_str.parse::<i32>() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Check if value is in valid range [-99, 99]
    if value < -99 || value > 99 {
        println!("invalid");
        return;
    }
    
    // Parse the second argument as mode
    let mode_str = &args[2];
    let mode_i32: i32 = match mode_str.parse::<i32>() {
        Ok(m) => m,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Check if mode is valid (0 or 1)
    if mode_i32 < 0 || mode_i32 > 1 {
        println!("invalid");
        return;
    }
    
    let mode = mode_i32 as u8;
    
    // Call the function
    match double_free_alias(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("invalid"),
    }
}
