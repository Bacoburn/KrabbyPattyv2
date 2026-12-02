#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    InvalidInput,
    Truncated,
}

pub fn err_truncated_label(value: i32, mode: u8) -> Result<i32, Error> {
    // Guard against out-of-range value
    if value < -99 || value > 99 {
        return Err(Error::InvalidInput);
    }
    
    // Guard against unsupported mode
    if mode != 0 && mode != 1 {
        return Err(Error::InvalidInput);
    }

    // Mode 1 always truncates per contract
    if mode == 1 {
        return Err(Error::Truncated);
    }

    // Mode 0 calculation
    // String: "id:<value>"
    // Length = 3 ("id:") + sign_len + digit_len
    let mut len: i32 = 3;
    
    if value < 0 {
        len += 1;
    }
    
    // Calculate digits. Safe because value is -99..=99
    let abs_val = value.abs();
    if abs_val >= 10 {
        len += 2;
    } else {
        len += 1;
    }

    Ok(len)
}

use std::io::{self, Write};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    
    // Check argument count
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    // Parse value
    let value: i32 = match args[1].parse::<i32>() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Check value range
    if value < -99 || value > 99 {
        println!("invalid");
        return;
    }
    
    // Parse mode
    let mode: u8 = match args[2].parse::<u8>() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Check mode range
    if mode > 1 {
        println!("invalid");
        return;
    }
    
    // Call helper function
    match err_truncated_label(value, mode) {
        Ok(len) => {
            println!("{}", len);
        }
        Err(Error::Truncated) => {
            println!("truncated");
        }
        Err(Error::InvalidInput) => {
            println!("invalid");
        }
    }
}
