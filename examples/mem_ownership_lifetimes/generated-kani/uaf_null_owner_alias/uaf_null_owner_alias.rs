use std::env;
use std::io::{self, Write};

pub fn uaf_null_owner_alias(value: i32, mode: u8) -> Option<i32> {
    // Validate value range
    if value < -99 || value > 99 {
        return None;
    }
    
    // Validate mode
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Mode 1 returns None (repairing the UAF)
    if mode == 1 {
        return None;
    }
    
    // Mode 0: return value + 9
    Some(value + 9)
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
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return Ok(());
        }
    };
    
    // Parse mode
    let mode: u8 = match args[2].parse::<u8>() {
        Ok(m) => m,
        Err(_) => {
            println!("invalid");
            return Ok(());
        }
    };
    
    // Validate ranges after parsing
    if value < -99 || value > 99 {
        println!("invalid");
        return Ok(());
    }
    
    if mode > 1 {
        println!("invalid");
        return Ok(());
    }
    
    // Call the function and handle result
    match uaf_null_owner_alias(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("invalid"),
    }
    
    Ok(())
}
