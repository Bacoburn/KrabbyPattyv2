use std::env;
use std::process;

pub fn uaf_list_successor(value: i32, mode: u8) -> Option<i32> {
    // Validate value range
    if value < -99 || value > 99 {
        return None;
    }
    
    // Validate mode
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Both modes return the same logical result: value + 2
    // Mode 0: read successor before freeing (safe)
    // Mode 1: "repaired" behavior - return the logically expected value
    Some(value + 2)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check number of arguments
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    // Parse first argument (value)
    let value_str = &args[1];
    let value: i32 = match value_str.parse() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Validate value range
    if value < -99 || value > 99 {
        println!("invalid");
        return;
    }
    
    // Parse second argument (mode)
    let mode_str = &args[2];
    let mode: u8 = match mode_str.parse() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Validate mode
    if mode != 0 && mode != 1 {
        println!("invalid");
        return;
    }
    
    // Compute result using the helper function
    match uaf_list_successor(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("invalid"),
    }
}
