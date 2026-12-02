use std::env;
use std::process;

pub fn oob_read_index(value: i32, mode: u8) -> Option<i32> {
    // Validate input ranges
    if value < -99 || value > 99 {
        return None;
    }
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Mode 1 returns None (repairing undefined behavior)
    if mode == 1 {
        return None;
    }
    
    // Mode 0: compute index and access array safely
    const SAMPLES: [i32; 5] = [3, 7, 11, 15, 19];
    let abs_value = value.abs();
    let index = (abs_value % 5) as usize;
    
    SAMPLES.get(index).copied()
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check argument count
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    // Parse first argument (value)
    let value_str = &args[1];
    let value: i32 = match value_str.parse::<i64>() {
        Ok(v) if v >= -99 && v <= 99 => v as i32,
        _ => {
            println!("invalid");
            return;
        }
    };
    
    // Parse second argument (mode)
    let mode_str = &args[2];
    let mode: u8 = match mode_str.parse::<u8>() {
        Ok(0) | Ok(1) => mode_str.parse::<u8>().unwrap(),
        _ => {
            println!("invalid");
            return;
        }
    };
    
    // Call helper function
    match oob_read_index(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("invalid"),
    }
}
