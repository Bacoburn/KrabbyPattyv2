use std::env;

pub fn oob_shift_elements(value: i32, mode: u8) -> Option<i32> {
    // Contract: Reject values outside -99..=99 and modes other than 0 or 1
    if value < -99 || value > 99 {
        return None;
    }
    
    if mode != 0 && mode != 1 {
        return None;
    }

    // Mode 1 is the repair path for undefined behavior (out of bounds memmove)
    if mode == 1 {
        return None;
    }

    // Mode 0: returns value + 2
    value.checked_add(2).map(|res| res)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    // Parse value
    let value = match args[1].parse::<i32>() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Parse mode
    let mode = match args[2].parse::<u8>() {
        Ok(m) => m,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Check ranges
    if value < -99 || value > 99 {
        println!("invalid");
        return;
    }
    
    if mode != 0 && mode != 1 {
        println!("invalid");
        return;
    }
    
    // Call the helper function
    match oob_shift_elements(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("invalid"),
    }
}
