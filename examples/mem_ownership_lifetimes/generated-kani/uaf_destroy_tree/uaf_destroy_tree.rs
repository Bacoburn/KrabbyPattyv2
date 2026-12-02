use std::env;
use std::process;

pub fn uaf_destroy_tree(value: i32, mode: u8) -> Option<i32> {
    // Validate value range
    if value < -99 || value > 99 {
        return None;
    }
    
    // Validate mode
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Compute the result
    let result = value.checked_sub(7)?;
    
    // Return the result
    Some(result)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check argument count
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    // Parse value
    let value: i32 = match args[1].parse() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Parse mode
    let mode: u8 = match args[2].parse() {
        Ok(m) => m,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Call the function
    match uaf_destroy_tree(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("invalid"),
    }
}
