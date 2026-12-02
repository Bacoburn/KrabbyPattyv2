use std::env;
use std::io::{self, Write};

pub fn ovf_sub_temperature(value: i32, mode: u8) -> Option<i32> {
    // Guard validity: check if value is within -99..=99 and mode is 0 or 1
    if !(value >= -99 && value <= 99) {
        return None;
    }
    if mode != 0 && mode != 1 {
        return None;
    }

    // Mode 1 returns None (repair for undefined behavior)
    if mode == 1 {
        return None;
    }

    // Mode 0: compute 99 - value.abs()
    let abs_value = value.unsigned_abs() as i32;
    let result = 99i32.checked_sub(abs_value);
    
    result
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
    let mode: u8 = match mode_str.parse::<u64>() {
        Ok(v) => {
            if v > 1 {
                println!("invalid");
                return;
            }
            v as u8
        },
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Call helper function
    match ovf_sub_temperature(value, mode) {
        Some(result) => {
            println!("{}", result);
        },
        None => {
            println!("overflow");
        }
    }
}
