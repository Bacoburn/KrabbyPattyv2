use std::env;
use std::io::{self, Write};

pub fn div_zero_remainder(value: i32, mode: u8) -> Option<i32> {
    // Guard checks
    if value < -99 || value > 99 {
        return None;
    }
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Mode logic
    match mode {
        0 => {
            let abs_value = value.abs();
            Some(abs_value.rem_euclid(7))
        },
        1 => None,
        _ => unreachable!(), // We already checked that mode is 0 or 1
    }
}

fn parse_int(s: &str, min: i32, max: i32) -> Option<i32> {
    if s.is_empty() {
        return None;
    }
    
    let bytes = s.as_bytes();
    let mut i = 0;
    let mut sign = 1;
    
    if bytes[i] == b'-' {
        sign = -1;
        i += 1;
    } else if bytes[i] == b'+' {
        i += 1;
    }
    
    if i >= bytes.len() {
        return None; // Only a sign was provided
    }
    
    let mut res: i64 = 0;
    while i < bytes.len() {
        let digit = bytes[i].wrapping_sub(b'0');
        if digit > 9 {
            return None; // Not a digit
        }
        res = res * 10 + digit as i64;
        i += 1;
    }
    
    let val = (res * sign) as i32;
    
    if val < min || val > max {
        return None;
    }
    
    Some(val)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    let value = match parse_int(&args[1], -99, 99) {
        Some(v) => v,
        None => {
            println!("invalid");
            return;
        }
    };
    
    let mode = match parse_int(&args[2], 0, 1) {
        Some(m) => m as u8,
        None => {
            println!("invalid");
            return;
        }
    };
    
    match div_zero_remainder(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("division error"),
    }
}
