use std::env;
use std::process;

pub fn dangling_return_local(value: i32, mode: u8) -> Option<i32> {
    // Validate input ranges
    if value < -99 || value > 99 {
        return None;
    }
    if mode > 1 {
        return None;
    }
    
    // Both modes return the same computed value
    Some(value + 7)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check exactly 3 arguments (program name, value, mode)
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    // Parse value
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
    
    // Parse mode
    let mode_str = &args[2];
    let mode: u8 = match mode_str.parse() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Validate mode range
    if mode > 1 {
        println!("invalid");
        return;
    }
    
    // Call the function and print result
    match dangling_return_local(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("invalid"),
    }
}
