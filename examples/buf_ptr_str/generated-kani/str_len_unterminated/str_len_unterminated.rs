use std::env;
use std::io::{self, Write};

pub fn str_len_unterminated(value: i32, mode: u8) -> Option<i32> {
    // Validate value range
    if value < -99 || value > 99 {
        return None;
    }
    
    // Validate mode
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Both modes return 3 as per the contract
    Some(3)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check argument count
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    // Parse VALUE
    let value_str = &args[1];
    let value: i32 = match value_str.parse() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Validate VALUE range
    if value < -99 || value > 99 {
        println!("invalid");
        return;
    }
    
    // Parse MODE
    let mode_str = &args[2];
    let mode: u8 = match mode_str.parse() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Validate MODE value
    if mode != 0 && mode != 1 {
        println!("invalid");
        return;
    }
    
    // Call the helper function
    match str_len_unterminated(value, mode) {
        Some(len) => println!("{}", len),
        None => println!("invalid"),
    }
}
