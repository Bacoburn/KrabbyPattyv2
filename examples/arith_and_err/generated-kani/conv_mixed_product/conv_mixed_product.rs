use std::io::{self, Write};

/// Converts a mixed-sign product based on `value` and `mode`.
/// Returns None if value is outside -99..=99 or mode is not 0/1.
pub fn conv_mixed_product(value: i32, mode: u8) -> Option<i64> {
    // Guard checks
    if value < -99 || value > 99 {
        return None;
    }
    if mode != 0 && mode != 1 {
        return None;
    }

    // Compute the result
    let abs_value = i64::from(value.abs());
    let magnitude = abs_value + 1;
    let correction = if mode == 0 { 2 } else { -2 };
    Some(correction * magnitude)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    
    // Check argument count
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    // Parse value
    let value_str = &args[1];
    let value: i32 = match value_str.parse::<i64>() {
        Ok(v) => {
            if v < -99 || v > 99 {
                println!("invalid");
                return;
            }
            v as i32
        },
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Parse mode
    let mode_str = &args[2];
    let mode: u8 = match mode_str.parse::<u8>() {
        Ok(m) => {
            if m > 1 {
                println!("invalid");
                return;
            }
            m
        },
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Compute result
    match conv_mixed_product(value, mode) {
        Some(result) => {
            println!("{}", result);
        },
        None => {
            println!("invalid conversion");
        }
    }
}
