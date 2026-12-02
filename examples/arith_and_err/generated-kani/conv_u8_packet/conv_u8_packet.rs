use std::env;
use std::io::{self, Write};

pub fn conv_u8_packet(value: i32, mode: u8) -> Option<u8> {
    // Apply guards before computing the result
    if value < -99 || value > 99 {
        return None;
    }
    
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Mode 0 returns Some(value.abs() as u8)
    if mode == 0 {
        Some(value.abs() as u8)
    } else {
        // Mode 1 returns None
        None
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check argument count
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    // Parse first argument (VALUE)
    let value_str = &args[1];
    let value: i32 = match value_str.parse::<i32>() {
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
    
    // Parse second argument (MODE)
    let mode_str = &args[2];
    let mode: u8 = match mode_str.parse::<u8>() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Check if mode is either 0 or 1
    if mode != 0 && mode != 1 {
        println!("invalid");
        return;
    }
    
    // Call the helper function
    let result = conv_u8_packet(value, mode);
    
    match result {
        Some(val) => {
            println!("{}", val);
        }
        None => {
            println!("invalid conversion");
        }
    }
}
