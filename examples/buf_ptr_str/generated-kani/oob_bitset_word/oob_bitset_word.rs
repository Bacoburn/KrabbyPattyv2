use std::env;
use std::io::{self, Write};

pub fn oob_bitset_word(value: i32, mode: u8) -> Option<i32> {
    // Reject values outside the valid range
    if value < -99 || value > 99 {
        return None;
    }
    
    // Reject invalid modes
    if mode != 0 && mode != 1 {
        return None;
    }
    
    if mode == 1 {
        // Mode 1 is undefined behavior in C, but we return None as per contract
        return None;
    }
    
    // Mode 0: Perform the bitwise computation
    let abs_val = value.abs() as u32;
    let bit_index = abs_val % 64;
    
    // The words array from the C code
    const WORDS: [u32; 2] = [0x55555555, 0xaaaaaaaa];
    
    // Look up the word using checked indexing
    let word = WORDS[(bit_index / 32) as usize];
    
    // Extract the bit at position (bit_index % 32)
    let result_bit = (word >> (bit_index % 32)) & 1;
    
    // Convert to i32 and return
    Some(result_bit as i32)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check number of arguments
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    // Parse the value argument
    let value_str = &args[1];
    let value: i32 = match value_str.parse::<i32>() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Check if value is within range [-99, 99]
    if value < -99 || value > 99 {
        println!("invalid");
        return;
    }
    
    // Parse the mode argument
    let mode_str = &args[2];
    let mode: u8 = match mode_str.parse::<u8>() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Check if mode is within range [0, 1]
    if mode > 1 {
        println!("invalid");
        return;
    }
    
    // Call the helper function
    match oob_bitset_word(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("invalid"),
    }
}
