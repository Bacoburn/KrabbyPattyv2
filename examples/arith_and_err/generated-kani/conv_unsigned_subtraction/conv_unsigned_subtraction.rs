use std::env;
use std::io::{self, Write};

pub fn conv_unsigned_subtraction(value: i32, mode: u8) -> Option<i64> {
    // Guard against invalid ranges
    if value < -99 || value > 99 {
        return None;
    }
    if mode != 0 && mode != 1 {
        return None;
    }

    match mode {
        0 => Some(i64::from(value.abs())),
        1 => Some(-5),
        _ => unreachable!(), // We already checked that mode is 0 or 1
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check argument count
    if args.len() != 3 {
        println!("invalid");
        return;
    }

    // Parse the first argument as i32
    let value = match args[1].parse::<i32>() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };

    // Parse the second argument as u8
    let mode = match args[2].parse::<u8>() {
        Ok(m) => m,
        Err(_) => {
            println!("invalid");
            return;
        }
    };

    // Validate ranges
    if value < -99 || value > 99 {
        println!("invalid");
        return;
    }
    
    if mode != 0 && mode != 1 {
        println!("invalid");
        return;
    }

    // Call the helper function
    match conv_unsigned_subtraction(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("invalid conversion"),
    }
}
