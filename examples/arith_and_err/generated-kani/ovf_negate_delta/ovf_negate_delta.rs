use std::env;
use std::io::{self, Write};

pub fn ovf_negate_delta(value: i32, mode: u8) -> Option<i32> {
    // Validate value range
    if value < -99 || value > 99 {
        return None;
    }
    
    // Validate mode
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Mode 1 returns None (overflow/undefined behavior repair)
    if mode == 1 {
        return None;
    }
    
    // Mode 0: negate the value
    value.checked_neg()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    
    // Check argument count
    if args.len() != 3 {
        println!("invalid");
        return Ok(());
    }
    
    // Parse value
    let value: i32 = match args[1].parse::<i32>() {
        Ok(v) => {
            if v < -99 || v > 99 {
                println!("invalid");
                return Ok(());
            }
            v
        },
        Err(_) => {
            println!("invalid");
            return Ok(());
        }
    };
    
    // Parse mode
    let mode: u8 = match args[2].parse::<u8>() {
        Ok(m) => {
            if m != 0 && m != 1 {
                println!("invalid");
                return Ok(());
            }
            m
        },
        Err(_) => {
            println!("invalid");
            return Ok(());
        }
    };
    
    // Call the helper function
    match ovf_negate_delta(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("overflow"),
    }
    
    Ok(())
}
