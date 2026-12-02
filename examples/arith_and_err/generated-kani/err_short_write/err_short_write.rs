use std::env;
use std::io::{self, Write};

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    InvalidInput,
    ShortWrite,
}

/// Processes `value` in `mode`.
/// 
/// - Returns `Ok(result)` on success.
/// - Returns `Err(InvalidInput)` if value is not in `-99..=99` or mode is not `0` or `1`.
/// - Returns `Err(ShortWrite)` if mode is `1` (simulating a short write error).
pub fn err_short_write(value: i32, mode: u8) -> Result<i32, Error> {
    // Validate mode
    if mode != 0 && mode != 1 {
        return Err(Error::InvalidInput);
    }
    
    // Validate value range
    if value < -99 || value > 99 {
        return Err(Error::InvalidInput);
    }
    
    // Calculate requested amount
    let requested = value.abs() as u32 + 1;
    
    // Mode 0 returns the calculated value
    if mode == 0 {
        Ok(requested as i32)
    } else {
        // Mode 1 simulates a short write error
        Err(Error::ShortWrite)
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check argument count
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    // Parse value
    let value_str = &args[1];
    let value: i32 = match value_str.parse::<i32>() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Parse mode
    let mode_str = &args[2];
    let mode: u8 = match mode_str.parse::<u8>() {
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
    
    if mode > 1 {
        println!("invalid");
        return;
    }
    
    // Call the helper function
    match err_short_write(value, mode) {
        Ok(result) => println!("{}", result),
        Err(Error::ShortWrite) => println!("short write"),
        Err(Error::InvalidInput) => println!("invalid"),
    }
}
