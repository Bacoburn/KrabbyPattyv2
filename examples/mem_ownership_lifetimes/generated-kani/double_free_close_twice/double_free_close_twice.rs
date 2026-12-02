use std::env;
use std::io::{self, Write};

pub fn double_free_close_twice(value: i32, mode: u8) -> Option<i32> {
    // Validate input ranges
    if value < -99 || value > 99 {
        return None;
    }
    if mode != 0 && mode != 1 {
        return None;
    }

    // Simulate the C handle with an Option<Box<i32>>
    let mut handle_buf = Some(Box::new(value + 11));
    
    // First close: free the buffer
    let _dropped = handle_buf.take();
    
    // Second close (only for mode 1): in C this would be undefined behavior,
    // but we simulate it as a no-op by doing nothing since handle_buf is now None
    if mode == 1 {
        // No operation needed - handle_buf is already None
    }
    
    // Return the computed value
    Some(value + 11)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check argc == 3
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    // Parse value
    let value_str = &args[1];
    let value: i32 = match value_str.parse::<i64>() {
        Ok(val) => {
            if val < -99 || val > 99 {
                println!("invalid");
                return;
            }
            val as i32
        },
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Parse mode
    let mode_str = &args[2];
    let mode: u8 = match mode_str.parse::<u64>() {
        Ok(val) => {
            if val > 1 {
                println!("invalid");
                return;
            }
            val as u8
        },
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Call the helper function
    match double_free_close_twice(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("invalid"),
    }
}
