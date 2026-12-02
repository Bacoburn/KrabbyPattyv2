use std::env;

pub fn ovf_midpoint(value: i32, mode: u8) -> Option<i32> {
    // Guard checks
    if value < -99 || value > 99 {
        return None;
    }
    if mode != 0 && mode != 1 {
        return None;
    }

    match mode {
        0 => Some(value + 1),
        1 => {
            // Mode 1: i32::MAX - value.abs() - 1
            let abs_val = value.unsigned_abs() as i64;
            let max_val = i32::MAX as i64;
            let result = max_val - abs_val - 1;
            
            // Check if the result fits in i32
            if result < i32::MIN as i64 || result > i32::MAX as i64 {
                None
            } else {
                Some(result as i32)
            }
        },
        _ => None,
    }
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
    let mode: u8 = match mode_str.parse::<i64>() {
        Ok(val) => {
            if val < 0 || val > 1 {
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
    
    // Call helper function
    match ovf_midpoint(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("overflow"),
    }
}
