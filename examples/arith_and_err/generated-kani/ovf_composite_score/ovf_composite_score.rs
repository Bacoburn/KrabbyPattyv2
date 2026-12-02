use std::env;
use std::process;

pub fn ovf_composite_score(value: i32, mode: u8) -> Option<i32> {
    // Guard against invalid ranges
    if value < -99 || value > 99 || (mode != 0 && mode != 1) {
        return None;
    }
    
    // Mode 0: Return 2 * value
    if mode == 0 {
        let val = value as i64;
        let scaled = val * 2i64; // Widened computation
        match i32::try_from(scaled) {
            Ok(s) => Some(s),
            Err(_) => None, // Should not happen for -99..=99
        }
    } else {
        // Mode 1: Return i32::MAX - 1 as defined in the contract
        Some(i32::MAX - 1)
    }
}

fn main() {
    let mut args = env::args().skip(1); // Skip program name
    
    // Read exactly two arguments
    let value_str = match args.next() {
        Some(s) => s,
        None => {
            println!("invalid");
            process::exit(0);
        }
    };
    
    let mode_str = match args.next() {
        Some(s) => s,
        None => {
            println!("invalid");
            process::exit(0);
        }
    };
    
    // Check for third argument (should not exist)
    if args.next().is_some() {
        println!("invalid");
        process::exit(0);
    }
    
    // Parse value
    let value: i32 = match value_str.parse::<i64>() {
        Ok(v) => {
            if v < -99 || v > 99 {
                println!("invalid");
                process::exit(0);
            }
            v as i32
        },
        Err(_) => {
            println!("invalid");
            process::exit(0);
        }
    };
    
    // Parse mode
    let mode: u8 = match mode_str.parse::<u32>() {
        Ok(v) => {
            if v > 1 {
                println!("invalid");
                process::exit(0);
            }
            v as u8
        },
        Err(_) => {
            println!("invalid");
            process::exit(0);
        }
    };
    
    // Call the helper function
    match ovf_composite_score(value, mode) {
        Some(score) => println!("{}", score),
        None => println!("overflow"),
    }
}
