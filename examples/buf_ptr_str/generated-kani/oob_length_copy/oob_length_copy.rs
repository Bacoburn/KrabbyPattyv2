use std::env;
use std::process;

pub fn oob_length_copy(value: i32, mode: u8) -> Option<i32> {
    // Validate input ranges
    if value < -99 || value > 99 {
        return None;
    }
    if mode != 0 && mode != 1 {
        return None;
    }

    // Mode 1 returns None to repair undefined behavior
    if mode == 1 {
        return None;
    }

    // Mode 0 computation
    let source = [value, value + 1, value + 2, value + 3, value + 4];
    let mut destination = [0; 4];
    
    // Copy 3 elements from source to destination
    let src_slice = source.get(0..3).unwrap();
    let dst_slice = destination.get_mut(0..3).unwrap();
    dst_slice.copy_from_slice(src_slice);
    
    // Return sum of first three elements
    Some(destination[0] + destination[1] + destination[2])
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    // Parse value
    let value: i32 = match args[1].parse() {
        Ok(v) => {
            if v < -99 || v > 99 {
                println!("invalid");
                return;
            }
            v
        },
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Parse mode
    let mode: u8 = match args[2].parse() {
        Ok(m) => {
            if m > 1 {
                println!("invalid");
                return;
            }
            m
        },
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Call the helper function
    match oob_length_copy(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("invalid"),
    }
}
