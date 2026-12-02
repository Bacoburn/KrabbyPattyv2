use std::env;
use std::io::{self, Write};

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    InvalidInput,
    MissingField,
}

pub fn err_short_parse(value: i32, mode: u8) -> Result<i32, Error> {
    if value < -99 || value > 99 || mode > 1 {
        return Err(Error::InvalidInput);
    }
    
    if mode == 0 {
        Ok(2 * value + 1)
    } else {
        Err(Error::MissingField)
    }
}

fn parse_i32(s: &str) -> Result<i32, Error> {
    s.parse::<i32>()
        .map_err(|_| Error::InvalidInput)
}

fn parse_u8(s: &str) -> Result<u8, Error> {
    let value = s.parse::<i32>()
        .map_err(|_| Error::InvalidInput)?;
    
    if value < 0 || value > 1 {
        return Err(Error::InvalidInput);
    }
    
    Ok(value as u8)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    
    if args.len() != 3 {
        println!("invalid");
        return Ok(());
    }
    
    let value_str = &args[1];
    let mode_str = &args[2];
    
    let value = match parse_i32(value_str) {
        Ok(v) => {
            if v < -99 || v > 99 {
                println!("invalid");
                return Ok(());
            }
            v
        }
        Err(_) => {
            println!("invalid");
            return Ok(());
        }
    };
    
    let mode = match parse_u8(mode_str) {
        Ok(m) => m,
        Err(_) => {
            println!("invalid");
            return Ok(());
        }
    };
    
    match err_short_parse(value, mode) {
        Ok(result) => {
            println!("{}", result);
        }
        Err(Error::MissingField) => {
            println!("missing field");
        }
        Err(Error::InvalidInput) => {
            // This case should not be reached with valid CLI inputs
            println!("invalid");
        }
    }
    
    Ok(())
}
