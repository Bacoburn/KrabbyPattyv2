use std::io::{self, Read};

pub enum Reading {
    Missing,
    Temperature(i32),
    Error(i32),
}

pub fn decode_reading(tag: i32, payload: Option<i32>) -> Option<Reading> {
    match tag {
        0 => Some(Reading::Missing),
        1 => match payload {
            Some(val) => Some(Reading::Temperature(val)),
            None => None,
        },
        2 => match payload {
            Some(val) => Some(Reading::Error(val)),
            None => None,
        },
        _ => None,
    }
}

fn main() {
    let mut input = String::new();
    match io::stdin().read_to_string(&mut input) {
        Ok(_) => {}
        Err(_) => {
            println!("invalid");
            return;
        }
    }

    // Parse the tag: up to 3 digits, optional sign? C's scanf("%3d") reads up to 3 digits.
    // Actually, %3d reads at most 3 decimal digits (not including sign). But C scanf with %d 
    // can read negative numbers too. The constraint %3d limits the number of digits to 3.
    // Let's handle this by reading the tag as a string and parsing it.
    
    let trimmed = input.trim_start();
    if trimmed.is_empty() {
        println!("invalid");
        return;
    }
    
    // Extract the tag part (up to 3 digits, possibly with sign)
    // C's scanf %3d: reads up to 3 digits. So the tag can be -99 to 999 or similar.
    // Actually, %3d means: read at most 3 characters that form a valid integer.
    // Let's find where the tag ends (whitespace or end of string)
    
    let tag_str: String = trimmed.chars().take_while(|c| c.is_digit(10) || *c == '-').collect();
    
    if tag_str.is_empty() {
        println!("invalid");
        return;
    }
    
    // Check if tag_str is at most 3 digits (excluding sign)
    let digits_count = tag_str.chars().filter(|c| c.is_digit(10)).count();
    if digits_count > 3 {
        println!("invalid");
        return;
    }
    
    let tag: i32 = match tag_str.parse::<i32>() {
        Ok(val) => val,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    if tag < 0 || tag > 2 {
        println!("invalid");
        return;
    }
    
    // Determine if there's a payload
    let remaining = &trimmed[tag_str.len()..];
    let remaining_trimmed = remaining.trim_start();
    
    let payload: Option<i32> = if tag == 0 {
        None // Missing doesn't need payload
    } else {
        if remaining_trimmed.is_empty() {
            // No payload provided
            None
        } else {
            // Extract payload: up to 8 digits
            let payload_str: String = remaining_trimmed.chars().take_while(|c| c.is_digit(10) || *c == '-').collect();
            if payload_str.is_empty() {
                None
            } else {
                let payload_digits_count = payload_str.chars().filter(|c| c.is_digit(10)).count();
                if payload_digits_count > 8 {
                    println!("invalid");
                    return;
                }
                match payload_str.parse::<i32>() {
                    Ok(val) => Some(val),
                    Err(_) => {
                        println!("invalid");
                        return;
                    }
                }
            }
        }
    };
    
    match decode_reading(tag, payload) {
        Some(reading) => {
            match reading {
                Reading::Missing => {
                    println!("missing");
                }
                Reading::Temperature(val) => {
                    println!("reading {}", val);
                }
                Reading::Error(val) => {
                    println!("error {}", val);
                }
            }
        }
        None => {
            println!("invalid");
        }
    }
}
