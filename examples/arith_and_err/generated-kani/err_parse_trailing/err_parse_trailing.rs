use std::str::FromStr;
use std::process::exit;

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    InvalidInput,
    BadNumber,
}

/// Core logic. Validates bounds and mode, then computes result or error.
/// Must be called by `main`.
pub fn err_parse_trailing(value: i32, mode: u8) -> Result<i32, Error> {
    // Check value range
    if value < -99 || value > 99 {
        return Err(Error::InvalidInput);
    }
    
    // Check mode
    if mode != 0 && mode != 1 {
        return Err(Error::InvalidInput);
    }
    
    // Mode 1 always returns BadNumber error
    if mode == 1 {
        return Err(Error::BadNumber);
    }
    
    // Mode 0 returns the value
    Ok(value)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    
    // Check argument count
    if args.len() != 3 {
        println!("invalid");
        exit(0);
    }
    
    // Parse value
    let value_str = &args[1];
    let value = match i32::from_str_radix(value_str, 10) {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            exit(0);
        }
    };
    
    // Check value range
    if value < -99 || value > 99 {
        println!("invalid");
        exit(0);
    }
    
    // Parse mode
    let mode_str = &args[2];
    let mode = match u8::from_str_radix(mode_str, 10) {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            exit(0);
        }
    };
    
    // Check mode range
    if mode > 1 {
        println!("invalid");
        exit(0);
    }
    
    // Call helper function
    match err_parse_trailing(value, mode) {
        Ok(result) => {
            println!("{}", result);
        }
        Err(Error::BadNumber) => {
            println!("bad number");
        }
        Err(Error::InvalidInput) => {
            println!("invalid");
        }
    }
}
