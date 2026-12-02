use std::fmt::Debug;
use std::cmp::PartialEq;
use std::cmp::Eq;

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    InvalidInput,
    Full,
}

pub fn err_capacity_full(value: i32, mode: u8) -> Result<i32, Error> {
    // Validate inputs before computing result
    if value < -99 || value > 99 {
        return Err(Error::InvalidInput);
    }
    if mode != 0 && mode != 1 {
        return Err(Error::InvalidInput);
    }

    // Mode 0: Return Ok(value + 2)
    if mode == 0 {
        Ok(value + 2)
    } else {
        // Mode 1: Return Error::Full as per contract
        Err(Error::Full)
    }
}

fn parse_strict_i32(s: &str) -> Option<i32> {
    if s.is_empty() {
        return None;
    }
    
    let chars: Vec<char> = s.chars().collect();
    let start_idx = if chars[0] == '+' || chars[0] == '-' { 1 } else { 0 };
    
    if start_idx >= s.len() {
        return None; // Sign only
    }
    
    if !chars[start_idx..].iter().all(|c| c.is_ascii_digit()) {
        return None;
    }
    
    let val: i32 = s[start_idx..].parse().ok()?;
    
    // Check range -99 to 99
    if val < -99 || val > 99 {
        return None;
    }
    
    Some(val)
}

fn parse_mode(s: &str) -> Option<u8> {
    let val = parse_strict_i32(s)?;
    if val == 0 || val == 1 {
        Some(val as u8)
    } else {
        None
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    let value = match parse_strict_i32(&args[1]) {
        Some(v) => v,
        None => {
            println!("invalid");
            return;
        }
    };
    
    let mode = match parse_mode(&args[2]) {
        Some(m) => m,
        None => {
            println!("invalid");
            return;
        }
    };
    
    match err_capacity_full(value, mode) {
        Ok(result) => println!("{}", result),
        Err(Error::Full) => println!("full"),
        Err(Error::InvalidInput) => println!("invalid"),
    }
}
