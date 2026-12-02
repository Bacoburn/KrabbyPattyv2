use std::env;
use std::process;

pub fn div_min_neg_one(value: i32, mode: u8) -> Option<i32> {
    // Guard for value range
    if value < -99 || value > 99 {
        return None;
    }
    // Guard for mode
    if mode != 0 && mode != 1 {
        return None;
    }

    match mode {
        0 => Some(-value),
        1 => None,
        _ => None, // unreachable due to above check
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    let value_str = &args[1];
    let mode_str = &args[2];
    
    let value = match value_str.parse::<i32>() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    if value < -99 || value > 99 {
        println!("invalid");
        return;
    }
    
    let mode = match mode_str.parse::<u8>() {
        Ok(m) => m,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    if mode != 0 && mode != 1 {
        println!("invalid");
        return;
    }
    
    match div_min_neg_one(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("division error"),
    }
}
