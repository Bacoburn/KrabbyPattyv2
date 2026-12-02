use std::env;

pub fn null_cursor_next(value: i32, mode: u8) -> Option<i32> {
    // Reject values outside -99..=99
    if value < -99 || value > 99 {
        return None;
    }
    
    // Reject modes other than 0 or 1
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Mode 0 returns Some(value + 4)
    if mode == 0 {
        return Some(value + 4);
    }
    
    // Mode 1 returns None (repairing undefined behavior)
    None
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check argument count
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
    
    // Call the helper function
    let result = null_cursor_next(value, mode);
    
    match result {
        Some(v) => println!("{}", v),
        None => println!("invalid"),
    }
}
