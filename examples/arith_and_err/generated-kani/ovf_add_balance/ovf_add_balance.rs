use std::env;
use std::io::{self, Write};

pub fn ovf_add_balance(value: i32, mode: u8) -> Option<i32> {
    // Guard: value must be within [-99, 99] and mode must be 0 or 1
    if !( -99..=99 ).contains(&value) || mode > 1 {
        return None;
    }
    
    // Mode 1 returns None (repaired undefined behavior)
    if mode == 1 {
        return None;
    }
    
    // Mode 0: compute 101 + value.abs()
    let balance = 100i32;
    let credit = value.unsigned_abs() as i32 + 1;
    
    // Use checked_add to prevent overflow
    balance.checked_add(credit)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check argument count
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    // Parse value
    let value: i32 = match args[1].parse() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Check value range
    if !( -99..=99 ).contains(&value) {
        println!("invalid");
        return;
    }
    
    // Parse mode
    let mode_raw: i32 = match args[2].parse() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Check mode range
    if !(0..=1).contains(&mode_raw) {
        println!("invalid");
        return;
    }
    
    let mode = mode_raw as u8;
    
    // Call helper and output result
    match ovf_add_balance(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("overflow"),
    }
}
