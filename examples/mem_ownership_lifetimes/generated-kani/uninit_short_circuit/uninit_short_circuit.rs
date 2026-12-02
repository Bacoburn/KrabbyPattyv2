use std::env;
use std::io::{self, Write};

pub fn uninit_short_circuit(value: i32, mode: u8) -> Option<i32> {
    // Contract-required validation before computation
    if value < -99 || value > 99 {
        return None;
    }
    if mode != 0 && mode != 1 {
        return None;
    }

    match mode {
        0 => Some(3 * value - 1),
        _ => None, // Mode 1: Repaired undefined behavior path
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    if args.len() != 3 {
        println!("invalid");
        return;
    }

    // Parse VALUE
    let value_str = &args[1];
    let value: i32 = match value_str.parse::<i32>() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    if value < -99 || value > 99 {
        println!("invalid");
        return;
    }

    // Parse MODE
    let mode_str = &args[2];
    let mode: u8 = match mode_str.parse::<u8>() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    if mode != 0 && mode != 1 {
        println!("invalid");
        return;
    }

    // Call the helper function
    let result = uninit_short_circuit(value, mode);
    
    match result {
        Some(v) => println!("{}", v),
        None => println!("invalid"),
    }
}
