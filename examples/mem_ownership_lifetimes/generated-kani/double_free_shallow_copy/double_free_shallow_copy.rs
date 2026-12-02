use std::env;
use std::str::FromStr;

pub fn double_free_shallow_copy(value: i32, mode: u8) -> Option<i32> {
    // Validate inputs
    if !(-99..=99).contains(&value) || (mode != 0 && mode != 1) {
        return None;
    }

    let result = value - 8;

    match mode {
        0 => {
            // Defined path: Simulate struct copy with independent ownership
            let owner_a = Box::new(result);
            
            // Deep clone to ensure independent ownership
            let owner_b = Box::new(*owner_a);
            
            // Read result from one of them
            let retrieved = *owner_a;
            
            // Drop both safely (no double free)
            drop(owner_a);
            drop(owner_b);
            
            Some(retrieved)
        },
        1 => {
            // Repaired path: Avoid double free
            let owner = Box::new(result);
            let retrieved = *owner;
            drop(owner); // Single free
            
            Some(retrieved)
        },
        _ => None, // This case should never be reached due to earlier validation
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    // Parse VALUE
    let value = match i32::from_str(&args[1]) {
        Ok(val) => {
            if val < -99 || val > 99 {
                println!("invalid");
                return;
            }
            val
        },
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Parse MODE
    let mode = match i32::from_str(&args[2]) {
        Ok(val) => {
            if val < 0 || val > 1 {
                println!("invalid");
                return;
            }
            val as u8
        },
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Call the function
    match double_free_shallow_copy(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("invalid"),
    }
}
