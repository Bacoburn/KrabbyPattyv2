use std::env;
use std::process;

pub fn uninit_partial_record(value: i32, mode: u8) -> Option<i32> {
    // Check if value is in valid range [-99, 99]
    if value < -99 || value > 99 {
        return None;
    }
    
    // Check if mode is in valid range [0, 1]  
    if mode > 1 {
        return None;
    }
    
    // Mode 0: return value - 3
    if mode == 0 {
        return value.checked_sub(3);
    }
    
    // Mode 1: return None (repaired undefined behavior)
    None
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    if args.len() != 3 {
        println!("invalid");
        process::exit(0);
    }
    
    let value_str = &args[1];
    let mode_str = &args[2];
    
    let value = match value_str.parse::<i32>() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            process::exit(0);
        }
    };
    
    if value < -99 || value > 99 {
        println!("invalid");
        process::exit(0);
    }
    
    let mode = match mode_str.parse::<u8>() {
        Ok(m) => m,
        Err(_) => {
            println!("invalid");
            process::exit(0);
        }
    };
    
    if mode > 1 {
        println!("invalid");
        process::exit(0);
    }
    
    match uninit_partial_record(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("invalid"),
    }
}
