use std::env;
use std::io::{self, Write};

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    InvalidInput,
    OutOfRange,
}

pub fn err_parse_range(value: i32, mode: u8) -> Result<i32, Error> {
    // Guard: Check if value is within the supported range
    if value < -99 || value > 99 {
        return Err(Error::InvalidInput);
    }
    
    // Guard: Check if mode is valid (0 or 1)
    if mode != 0 && mode != 1 {
        return Err(Error::InvalidInput);
    }
    
    // Mode 0 returns the value
    if mode == 0 {
        Ok(value)
    } else {
        // Mode 1 returns OutOfRange error
        Err(Error::OutOfRange)
    }
}

fn parse_i32(s: &str, min: i32, max: i32) -> Result<i32, Error> {
    if s.is_empty() {
        return Err(Error::InvalidInput);
    }
    
    // Check for valid characters
    let mut chars = s.chars().peekable();
    let start_char = chars.next().unwrap(); // Safe because we checked is_empty
    
    // First character can be +, -, or digit
    if start_char != '+' && start_char != '-' && !start_char.is_ascii_digit() {
        return Err(Error::InvalidInput);
    }
    
    // Check the rest of the characters
    for ch in chars {
        if !ch.is_ascii_digit() {
            return Err(Error::InvalidInput);
        }
    }
    
    // Parse using standard library which handles overflow
    match s.parse::<i32>() {
        Ok(value) => {
            if value < min || value > max {
                Err(Error::InvalidInput)
            } else {
                Ok(value)
            }
        },
        Err(_) => Err(Error::InvalidInput),
    }
}

fn parse_u8(s: &str, min: u8, max: u8) -> Result<u8, Error> {
    if s.is_empty() {
        return Err(Error::InvalidInput);
    }
    
    // Check for valid characters
    let mut chars = s.chars().peekable();
    let start_char = chars.next().unwrap(); // Safe because we checked is_empty
    
    // First character can be +, -, or digit
    if start_char != '+' && start_char != '-' && !start_char.is_ascii_digit() {
        return Err(Error::InvalidInput);
    }
    
    // Check the rest of the characters
    for ch in chars {
        if !ch.is_ascii_digit() {
            return Err(Error::InvalidInput);
        }
    }
    
    // Parse using standard library which handles overflow
    match s.parse::<u8>() {
        Ok(value) => {
            if value < min || value > max {
                Err(Error::InvalidInput)
            } else {
                Ok(value)
            }
        },
        Err(_) => Err(Error::InvalidInput),
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    
    // Check argument count
    if args.len() != 3 {
        println!("invalid");
        return Ok(());
    }
    
    // Parse value argument
    let value_str = &args[1];
    let value = match parse_i32(value_str, -99, 99) {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return Ok(());
        }
    };
    
    // Parse mode argument
    let mode_str = &args[2];
    let mode = match parse_u8(mode_str, 0, 1) {
        Ok(m) => m,
        Err(_) => {
            println!("invalid");
            return Ok(());
        }
    };
    
    // Call the helper function
    match err_parse_range(value, mode) {
        Ok(result) => {
            println!("{}", result);
        },
        Err(Error::OutOfRange) => {
            println!("out of range");
        },
        Err(Error::InvalidInput) => {
            println!("invalid");
        }
    }
    
    Ok(())
}
