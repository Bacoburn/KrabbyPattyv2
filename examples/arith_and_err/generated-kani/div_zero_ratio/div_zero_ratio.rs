use std::env;
use std::process;

pub fn div_zero_ratio(value: i32, mode: u8) -> Option<i32> {
    // Guard checks
    if value < -99 || value > 99 {
        return None;
    }
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Mode 1 returns None immediately
    if mode == 1 {
        return None;
    }
    
    // Mode 0: divide by 4
    value.checked_div(4)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check argument count
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    // Parse value
    let value_str = &args[1];
    let value: i32 = match value_str.parse::<i32>() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Check value range
    if value < -99 || value > 99 {
        println!("invalid");
        return;
    }
    
    // Parse mode
    let mode_str = &args[2];
    let mode: u8 = match mode_str.parse::<u8>() {
        Ok(m) => m,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Check mode range
    if mode != 0 && mode != 1 {
        println!("invalid");
        return;
    }
    
    // Compute result
    let result = div_zero_ratio(value, mode);
    
    // Output result
    match result {
        Some(v) => println!("{}", v),
        None => println!("division error"),
    }
}
