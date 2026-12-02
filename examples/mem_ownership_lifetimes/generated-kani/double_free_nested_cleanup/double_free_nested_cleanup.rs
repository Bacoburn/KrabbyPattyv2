use std::env;
use std::process::exit;

pub fn double_free_nested_cleanup(value: i32, mode: u8) -> Option<i32> {
    // Validate input ranges
    if value < -99 || value > 99 {
        return None;
    }
    if mode > 1 {
        return None;
    }

    // Create container with owned child
    let child = Box::new(4 * value);
    let result = *child;
    
    // The container owns the child and will drop it exactly once
    // when it goes out of scope
    Some(result)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    // Parse value
    let value_str = &args[1];
    let value: i32;
    match value_str.parse::<i32>() {
        Ok(v) => {
            if v < -99 || v > 99 {
                println!("invalid");
                return;
            }
            value = v;
        },
        Err(_) => {
            println!("invalid");
            return;
        }
    }
    
    // Parse mode
    let mode_str = &args[2];
    let mode: u8;
    match mode_str.parse::<u8>() {
        Ok(m) => {
            if m > 1 {
                println!("invalid");
                return;
            }
            mode = m;
        },
        Err(_) => {
            println!("invalid");
            return;
        }
    }
    
    // Call the helper function
    match double_free_nested_cleanup(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("invalid"),
    }
}
