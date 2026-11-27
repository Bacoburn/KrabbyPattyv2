#[cfg(test)]
use crate::runtime::{sync, thread};
#[cfg(not(test))]
use std::{sync, thread};

pub fn compute(input: u8) -> Vec<i64> {
    let counter = sync::Arc::new(sync::atomic::AtomicI64::new(0));
    let mut handles = Vec::new();

    for _ in 0..2 {
        let counter_clone = sync::Arc::clone(&counter);
        let n = input as usize;
        let handle = thread::spawn(move || {
            for _ in 0..n {
                counter_clone.fetch_add(1, sync::atomic::Ordering::Relaxed);
            }
        });
        handles.push(handle);
    }

    for handle in handles {
        if let Err(_) = handle.join() {
            eprint!("worker failed\n");
            std::process::exit(1);
        }
    }

    let result = counter.load(sync::atomic::Ordering::Relaxed);
    vec![result]
}

fn main() {
    use std::io::Read;

    let mut buf = [0u8; 64];
    let stdin = std::io::stdin();
    let mut handle = stdin.lock();
    let n_read = match handle.read(&mut buf) {
        Ok(n) => n,
        Err(_) => {
            println!("invalid");
            return;
        }
    };

    if n_read == 0 {
        println!("invalid");
        return;
    }

    // Parse the input: scanf("%2d") reads at most 2 digits as an integer
    // We need to extract a valid integer from the input
    let input_str = std::str::from_utf8(&buf[..n_read]).unwrap_or("");
    
    // scanf("%2d") - reads an optional sign followed by at most 2 digits
    // We need to match the behavior: read whitespace, then optional +/-, then digits (max 2)
    let trimmed = input_str.trim_start();
    
    // Skip leading whitespace is already done
    // Now parse: optional sign, then up to 2 digits
    let mut idx = 0;
    let bytes = trimmed.as_bytes();
    
    // Check if there's a sign
    if idx < bytes.len() && (bytes[idx] == b'-' || bytes[idx] == b'+') {
        // Negative numbers are invalid per the C code (n < 0 check)
        if bytes[idx] == b'-' {
            println!("invalid");
            return;
        }
        idx += 1;
    }
    
    // Now read at most 2 digits
    let mut value: i64 = 0;
    let mut digit_count = 0;
    while idx < bytes.len() && digit_count < 2 && bytes[idx].is_ascii_digit() {
        value = value * 10 + (bytes[idx] - b'0') as i64;
        digit_count += 1;
        idx += 1;
    }
    
    if digit_count == 0 {
        println!("invalid");
        return;
    }
    
    // The C code requires exactly the format where scanf succeeds
    // scanf("%2d") will consume the sign and up to 2 digits
    // If we have a valid number, check range
    if value < 0 || value > 8 {
        println!("invalid");
        return;
    }
    
    let input_u8 = value as u8;
    let result = compute(input_u8);
    
    // Print values separated by spaces with one final newline
    let values: Vec<String> = result.iter().map(|v| v.to_string()).collect();
    println!("{}", values.join(" "));
}
