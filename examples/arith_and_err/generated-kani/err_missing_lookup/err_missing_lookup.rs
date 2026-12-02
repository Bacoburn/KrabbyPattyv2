use std::env;
use std::process;

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    InvalidInput,
    Missing,
}

pub fn err_missing_lookup(value: i32, mode: u8) -> Result<i32, Error> {
    if mode != 0 && mode != 1 {
        return Err(Error::InvalidInput);
    }
    if value < -99 || value > 99 {
        return Err(Error::InvalidInput);
    }
    
    if mode == 0 {
        Ok(value + 10)
    } else {
        Err(Error::Missing)
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    let value_str = &args[1];
    let mode_str = &args[2];
    
    // Parse value
    let value: i32 = match value_str.parse() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    if value < -99 || value > 99 {
        println!("invalid");
        return;
    }
    
    // Parse mode
    let mode: u8 = match mode_str.parse() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    if mode != 0 && mode != 1 {
        println!("invalid");
        return;
    }
    
    // Call the helper function
    match err_missing_lookup(value, mode) {
        Ok(result) => println!("{}", result),
        Err(Error::InvalidInput) => println!("invalid"),
        Err(Error::Missing) => println!("missing"),
    }
}
