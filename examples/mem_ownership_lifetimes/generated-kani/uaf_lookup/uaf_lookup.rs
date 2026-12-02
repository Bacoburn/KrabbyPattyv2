#!/usr/bin/env rustc --edition=2021 -F unsafe-code

use std::env;
use std::io::{self, Write};

pub fn uaf_lookup(value: i32, mode: u8) -> Option<i32> {
    if value < -99 || value > 99 {
        return None;
    }
    
    if mode > 1 {
        return None;
    }
    
    if mode == 0 {
        let record = Box::new(value + 3);
        let lookup_val = *record;
        // The record is dropped here, but we've already read the value
        Some(lookup_val)
    } else {
        // Mode 1: "deletes the record before lookup and returns None"
        // This simulates the repair of undefined behavior
        None
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    // Parse value
    let value_str = &args[1];
    let value: i32 = match value_str.parse() {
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
    
    // Parse mode
    let mode_str = &args[2];
    let mode: u8 = match mode_str.parse() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    if mode > 1 {
        println!("invalid");
        return;
    }
    
    let result = uaf_lookup(value, mode);
    
    match result {
        Some(val) => println!("{}", val),
        None => println!("invalid"),
    }
}
