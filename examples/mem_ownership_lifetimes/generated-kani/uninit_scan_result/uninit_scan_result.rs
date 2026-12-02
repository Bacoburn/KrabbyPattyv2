use std::env;
use std::io::{self, Write};

pub fn uninit_scan_result(value: i32, mode: u8) -> Option<i32> {
    if value < -99 || value > 99 {
        return None;
    }
    if mode != 0 && mode != 1 {
        return None;
    }
    
    match mode {
        0 => Some(value),
        1 => None, // Contract: Mode 1 returns None (repaired UB)
        _ => None,
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    
    if args.len() != 3 {
        println!("invalid");
        return Ok(());
    }
    
    let value_str = &args[1];
    let mode_str = &args[2];
    
    let parsed_value: i32 = match value_str.parse() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return Ok(());
        }
    };
    
    let parsed_mode: u8 = match mode_str.parse() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return Ok(());
        }
    };
    
    let result = uninit_scan_result(parsed_value, parsed_mode);
    
    match result {
        Some(v) => println!("{}", v),
        None => println!("invalid"),
    }
    
    Ok(())
}
