use std::env;
use std::process;

pub fn dangling_vla_view(value: i32, mode: u8) -> Option<i32> {
    // Validate input ranges
    if value < -99 || value > 99 {
        return None;
    }
    if mode != 0 && mode != 1 {
        return None;
    }

    // Calculate length as in the C code
    let abs_value = value.unsigned_abs();
    let length = 1 + (abs_value % 4);
    let length_i32 = length as i32;
    let core_val = value - length_i32;

    // Mode 0: Copy the value to a local variable before the VLA goes out of scope
    if mode == 0 {
        let saved = core_val;
        Some(saved)
    } else {
        // Mode 1: Simulate undefined behavior by keeping an owned buffer alive
        // This replicates the "repaired result" requirement from the contract
        let buffer = Box::new(core_val);
        Some(*buffer)
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check number of arguments
    if args.len() != 3 {
        println!("invalid");
        process::exit(0);
    }

    // Parse value
    let value: i32 = match args[1].parse() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            process::exit(0);
        }
    };

    // Parse mode
    let mode: u8 = match args[2].parse() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            process::exit(0);
        }
    };

    // Validate ranges
    if value < -99 || value > 99 {
        println!("invalid");
        process::exit(0);
    }
    
    if mode != 0 && mode != 1 {
        println!("invalid");
        process::exit(0);
    }

    // Call the helper function
    let result = dangling_vla_view(value, mode);
    
    match result {
        Some(val) => println!("{}", val),
        None => println!("invalid"),
    }
}
