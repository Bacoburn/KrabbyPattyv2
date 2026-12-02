use std::env;
use std::io::{self, Write};

pub fn div_min_wide_quotient(value: i32, mode: u8) -> Option<i64> {
    if value < -99 || value > 99 || mode != 0 && mode != 1 {
        return None;
    }
    
    match mode {
        0 => {
            let widened_value: i64 = i64::from(value);
            Some(widened_value / 2)
        },
        1 => {
            // Contract repair for UB path
            Some(2_147_483_648)
        },
        _ => unreachable!(), // Already guarded above
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    let value: i32 = match args[1].parse::<i32>() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    let mode: u8 = match args[2].parse::<u8>() {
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
    
    if mode != 0 && mode != 1 {
        println!("invalid");
        return;
    }
    
    let result = div_min_wide_quotient(value, mode);
    
    match result {
        Some(v) => println!("{}", v),
        None => println!("division error"),
    }
}
