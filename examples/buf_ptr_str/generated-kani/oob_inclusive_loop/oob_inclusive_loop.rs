#![forbid(unsafe_code)]
#![deny(clippy::all)]

use std::env;
use std::io::{self, Write};

pub fn oob_inclusive_loop(value: i32, mode: u8) -> Option<i32> {
    // Validate value range
    if !(-99..=99).contains(&value) {
        return None;
    }
    
    // Validate mode
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Mode 1 returns None (repaired undefined behavior)
    if mode == 1 {
        return None;
    }
    
    // Mode 0: compute sum of [value, 3, 5, 7]
    // This is equivalent to value + 3 + 5 + 7 = value + 114
    Some(value + 15)
}

fn parse_cli_arg(text: &str, minimum: i32, maximum: i32) -> Option<i32> {
    // Parse the string as an i64 to handle potential overflow
    let parsed_value = text.parse::<i64>().ok()?;
    
    // Check if value is within range
    if parsed_value < minimum.into() || parsed_value > maximum.into() {
        return None;
    }
    
    Some(parsed_value as i32)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check number of arguments
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    let value_str = &args[1];
    let mode_str = &args[2];
    
    // Parse value
    let value = parse_cli_arg(value_str, -99, 99);
    if value.is_none() {
        println!("invalid");
        return;
    }
    
    // Parse mode
    let mode = parse_cli_arg(mode_str, 0, 1);
    if mode.is_none() {
        println!("invalid");
        return;
    }
    
    // Call the function
    let result = oob_inclusive_loop(value.unwrap(), mode.unwrap() as u8);
    
    // Print result or "invalid"
    match result {
        Some(val) => println!("{}", val),
        None => println!("invalid"),
    }
}
