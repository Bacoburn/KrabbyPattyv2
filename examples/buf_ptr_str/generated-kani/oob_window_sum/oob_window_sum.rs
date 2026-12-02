use std::env;
use std::io::{self, Write};

pub fn oob_window_sum(value: i32, mode: u8) -> Option<i32> {
    // Return None if mode is not 0
    if mode != 0 {
        return None;
    }
    
    // Return None if value is outside the valid range
    if !(-99..=99).contains(&value) {
        return None;
    }
    
    // Compute the start index
    let start = (value.abs() % 3) as usize;
    
    // Fixed array
    let readings = [2, 4, 6, 8];
    
    // Get the slice and match it to extract elements
    let window = readings.get(start..start + 2)?;
    let [left, right] = [window[0], window[1]];
    
    Some(left + right)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check if we have exactly two arguments (excluding program name)
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    // Parse the value
    let value_str = &args[1];
    let value: i32 = match value_str.parse() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Check if value is in valid range
    if value < -99 || value > 99 {
        println!("invalid");
        return;
    }
    
    // Parse the mode
    let mode_str = &args[2];
    let mode: u8 = match mode_str.parse() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Check if mode is valid (0 or 1)
    if mode > 1 {
        println!("invalid");
        return;
    }
    
    // Compute the result
    match oob_window_sum(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("invalid"),
    }
}
