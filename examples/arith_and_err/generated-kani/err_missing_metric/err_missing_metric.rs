use std::io::{self, Write};

/// Errors returned by `err_missing_metric`.
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    /// The input value or mode was outside the supported range.
    InvalidInput,
    /// The input mode indicates a missing metric (mode 1).
    MissingMetric,
}

/// Compute a score based on `value` and `mode`.
///
/// # Arguments
/// * `value` - An integer in `-99..=99`.
/// * `mode` - Must be `0` or `1`.
///
/// # Returns
/// * `Ok(result)` if mode is 0. The result is `2 * |value| + 10`.
/// * `Err(MissingMetric)` if mode is 1.
/// * `Err(InvalidInput)` if value is outside `-99..=99` or mode is not 0/1.
pub fn err_missing_metric(value: i32, mode: u8) -> Result<i32, Error> {
    // Validate mode
    if mode > 1 {
        return Err(Error::InvalidInput);
    }
    
    // Validate value range
    if value < -99 || value > 99 {
        return Err(Error::InvalidInput);
    }
    
    // Handle missing metric case
    if mode == 1 {
        return Err(Error::MissingMetric);
    }
    
    // Compute result for mode 0
    let reading = value.abs();
    Ok(2 * reading + 10)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    
    // Check argument count
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    // Parse value
    let value_str = &args[1];
    let value: i32 = match value_str.parse::<i32>() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Check value range
    if value < -99 || value > 99 {
        println!("invalid");
        return;
    }
    
    // Parse mode
    let mode_str = &args[2];
    let mode: u8 = match mode_str.parse::<u8>() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Check mode range
    if mode > 1 {
        println!("invalid");
        return;
    }
    
    // Call the function and handle result
    match err_missing_metric(value, mode) {
        Ok(result) => println!("{}", result),
        Err(Error::MissingMetric) => println!("missing metric"),
        Err(Error::InvalidInput) => println!("invalid"),
    }
}
