use std::env;
use std::io::{self, Write};

pub fn conv_float_precision(value: i32, mode: u8) -> Option<i32> {
    // Guard against invalid value range
    if value < -99 || value > 99 {
        return None;
    }
    
    // Guard against invalid mode
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Mode 0 returns the value as-is
    if mode == 0 {
        Some(value)
    } else {
        // Mode 1 computes 16_777_217 + 2 * abs(value)
        let abs_value = value.abs();
        // Since abs_value is at most 99, 2 * 99 = 198
        // 16_777_217 + 198 = 16_777_415 which fits in i32
        Some(16_777_217 + 2 * abs_value)
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check argument count
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    // Parse VALUE
    let value_str = &args[1];
    let value: i32 = match value_str.parse() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Check VALUE range
    if value < -99 || value > 99 {
        println!("invalid");
        return;
    }
    
    // Parse MODE
    let mode_str = &args[2];
    let mode: u8 = match mode_str.parse() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Check MODE range
    if mode > 1 {
        println!("invalid");
        return;
    }
    
    // Call the helper function
    match conv_float_precision(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("invalid conversion"),
    }
}
