use std::process;

pub fn conv_fractional_to_int(value: i32, mode: u8) -> Option<i32> {
    // Apply the guard before computing the result
    if value < -99 || value > 99 || (mode != 0 && mode != 1) {
        return None;
    }
    
    // Mode 0 returns the value as is
    if mode == 0 {
        Some(value)
    } else {
        // Mode 1 always returns None
        None
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    
    // Check argument count
    if args.len() != 3 {
        println!("invalid");
        process::exit(0);
    }
    
    // Parse value
    let value = match args[1].parse::<i32>() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            process::exit(0);
        }
    };
    
    // Parse mode
    let mode = match args[2].parse::<u8>() {
        Ok(m) => {
            if m > 1 {
                println!("invalid");
                process::exit(0);
            }
            m
        }
        Err(_) => {
            println!("invalid");
            process::exit(0);
        }
    };
    
    // Call the helper function
    match conv_fractional_to_int(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("invalid conversion"),
    }
}
