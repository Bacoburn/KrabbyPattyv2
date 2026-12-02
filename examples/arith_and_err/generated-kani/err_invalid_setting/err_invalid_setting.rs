use std::env;
use std::io::{self, Write};

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    InvalidInput,
    BadSetting,
}

pub fn err_invalid_setting(value: i32, mode: u8) -> Result<i32, Error> {
    // Validate mode
    if mode != 0 && mode != 1 {
        return Err(Error::InvalidInput);
    }
    
    // Validate value range
    if value < -99 || value > 99 {
        return Err(Error::InvalidInput);
    }
    
    // Apply adjustment based on mode
    if mode == 0 {
        Ok(value + 6)
    } else {
        // Mode 1 should return BadSetting error
        Err(Error::BadSetting)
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
    let value = match args[1].parse::<i32>() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Parse mode
    let mode = match args[2].parse::<u8>() {
        Ok(m) => m,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Call the helper function
    match err_invalid_setting(value, mode) {
        Ok(result) => {
            println!("{}", result);
        }
        Err(Error::BadSetting) => {
            println!("bad setting");
        }
        Err(Error::InvalidInput) => {
            println!("invalid");
        }
    }
}
