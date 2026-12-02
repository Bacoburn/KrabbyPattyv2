use std::env;
use std::io::{self, Write};

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    InvalidInput,
    MissingSeparator,
}

pub fn err_missing_separator(value: i32, mode: u8) -> Result<i32, Error> {
    // Guard checks
    if mode != 0 && mode != 1 {
        return Err(Error::InvalidInput);
    }
    
    if value < -99 || value > 99 {
        return Err(Error::InvalidInput);
    }
    
    // Mode-specific logic
    if mode == 0 {
        // For mode 0, we construct the record "aX:b" where X is the last digit of abs(value)
        // The colon is always at index 2, so find_colon returns 2, and we add 1 to get 3
        Ok(3)
    } else {
        // Mode 1 should return MissingSeparator according to contract
        Err(Error::MissingSeparator)
    }
}

fn main() -> Result<(), io::Error> {
    let args: Vec<String> = env::args().collect();
    
    if args.len() != 3 {
        println!("invalid");
        return Ok(());
    }
    
    // Parse value
    let value_str = &args[1];
    let value: i32 = value_str.parse()
        .map_err(|_| {
            println!("invalid");
            io::Error::new(io::ErrorKind::InvalidInput, "parse error")
        })?;
    
    // Parse mode
    let mode_str = &args[2];
    let mode: u8 = mode_str.parse()
        .map_err(|_| {
            println!("invalid");
            io::Error::new(io::ErrorKind::InvalidInput, "parse error")
        })?;
    
    if mode != 0 && mode != 1 {
        println!("invalid");
        return Ok(());
    }
    
    match err_missing_separator(value, mode) {
        Ok(offset) => {
            println!("{}", offset);
        }
        Err(Error::InvalidInput) => {
            println!("invalid");
        }
        Err(Error::MissingSeparator) => {
            println!("missing separator");
        }
    }
    
    Ok(())
}
