use std::env;

pub fn double_free_moved_job(value: i32, mode: u8) -> Option<i32> {
    // Check value range [-99, 99]
    if value < -99 || value > 99 {
        return None;
    }
    
    // Check mode range {0, 1}
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Compute result: value - 5
    let result = value - 5;
    
    // Both modes return the same computed result
    // Mode 1 in C had undefined behavior, but Rust repairs it by returning the result
    Some(result)
}

fn main() {
    let mut args = env::args();
    args.next(); // Skip program name
    
    // Read value and mode arguments
    let value_arg = match args.next() {
        Some(arg) => arg,
        None => {
            println!("invalid");
            return;
        }
    };
    
    let mode_arg = match args.next() {
        Some(arg) => arg,
        None => {
            println!("invalid");
            return;
        }
    };
    
    // Check for extra arguments
    if args.next().is_some() {
        println!("invalid");
        return;
    }
    
    // Parse value
    let value = match value_arg.parse::<i32>() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Parse mode
    let mode = match mode_arg.parse::<u8>() {
        Ok(m) => m,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Validate ranges and compute result
    let result = double_free_moved_job(value, mode);
    
    match result {
        Some(v) => println!("{}", v),
        None => println!("invalid"),
    }
}
