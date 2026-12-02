use std::env;

pub fn str_scan_set_unterminated(value: i32, mode: u8) -> Option<i32> {
    // Reject values outside the valid range
    if value < -99 || value > 99 {
        return None;
    }
    
    // Reject modes other than 0 or 1
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Mode 0 returns 1 as specified
    if mode == 0 {
        return Some(1);
    }
    
    // Mode 1 returns 2 as per the contract's repaired behavior
    Some(2)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check for exactly two arguments (excluding program name)
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    // Parse the value argument
    let value = match args[1].parse::<i32>() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Parse the mode argument
    let mode = match args[2].parse::<u8>() {
        Ok(m) => m,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Call the helper function
    match str_scan_set_unterminated(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("invalid"),
    }
}
