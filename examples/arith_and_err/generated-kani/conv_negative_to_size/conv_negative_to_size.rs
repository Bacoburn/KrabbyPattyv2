#!/usr/bin/env rustc --edition=2021 -F unsafe-code

use std::env;
use std::io::{self, Write};

pub fn conv_negative_to_size(value: i32, mode: u8) -> Option<usize> {
    // Guard checks
    if value < -99 || value > 99 {
        return None;
    }
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Mode 0: return absolute value as usize
    if mode == 0 {
        Some(value.abs() as usize)
    } else {
        // Mode 1: return None (the "buggy" path)
        None
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    
    // Check argument count
    if args.len() != 3 {
        println!("invalid");
        return Ok(());
    }
    
    // Parse value
    let value: i32 = match args[1].parse() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return Ok(());
        }
    };
    
    // Check value range
    if value < -99 || value > 99 {
        println!("invalid");
        return Ok(());
    }
    
    // Parse mode
    let mode: u8 = match args[2].parse() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return Ok(());
        }
    };
    
    // Check mode range
    if mode > 1 {
        println!("invalid");
        return Ok(());
    }
    
    // Compute result
    let result = conv_negative_to_size(value, mode);
    
    // Output result
    match result {
        Some(v) => println!("{}", v),
        None => println!("invalid conversion"),
    }
    
    Ok(())
}
