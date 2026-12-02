use std::env;
use std::process;

pub fn uninit_heap_field(value: i32, mode: u8) -> Option<i32> {
    // Reject values outside -99..=99
    if value < -99 || value > 99 {
        return None;
    }
    
    // Reject modes other than 0 or 1
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Mode 0: Compute 2 * value + 4
    if mode == 0 {
        let result = 2 * value + 4;
        Some(result)
    } else {
        // Mode 1: Return None to repair undefined behavior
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
    
    // Parse first argument as i32
    let value = match args[1].parse::<i32>() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Check if value is in range [-99, 99]
    if value < -99 || value > 99 {
        println!("invalid");
        return;
    }
    
    // Parse second argument as u8
    let mode = match args[2].parse::<u8>() {
        Ok(m) => m,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Check if mode is in range [0, 1]
    if mode > 1 {
        println!("invalid");
        return;
    }
    
    // Call the helper function
    match uninit_heap_field(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("invalid"),
    }
}
