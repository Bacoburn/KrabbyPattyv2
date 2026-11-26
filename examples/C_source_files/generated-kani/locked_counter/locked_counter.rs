use std::io::{self, Read};
use std::sync::{Arc, Mutex};
use std::thread;

fn read_pct5d(input: &str, pos: &mut usize) -> Option<i32> {
    let bytes = input.as_bytes();
    let mut p = *pos;
    
    if p >= bytes.len() {
        return None;
    }
    
    let mut sign = 1i32;
    if bytes[p] == b'+' || bytes[p] == b'-' {
        if bytes[p] == b'-' {
            sign = -1;
        }
        p += 1;
        if p >= bytes.len() {
            return None;
        }
    }
    
    // Need exactly 5 digits
    for i in 0..5 {
        let idx = p + i;
        if idx >= bytes.len() {
            return None;
        }
        if !bytes[idx].is_ascii_digit() {
            return None;
        }
    }
    
    // After the 5 digits, must not be followed by another digit
    let after_idx = p + 5;
    if after_idx < bytes.len() && bytes[after_idx].is_ascii_digit() {
        return None;
    }
    
    let mut val = 0i32;
    for i in 0..5 {
        let d = (bytes[p + i] - b'0') as i32;
        val = val * 10 + d;
    }
    
    val *= sign;
    *pos = after_idx;
    
    Some(val)
}

fn parse_repetitions(input: &str) -> Result<u32, ()> {
    // Skip leading whitespace
    let mut pos = 0usize;
    let bytes = input.as_bytes();
    while pos < bytes.len() && (bytes[pos] == b' ' || bytes[pos] == b'\t' || bytes[pos] == b'\n' || bytes[pos] == b'\r') {
        pos += 1;
    }
    
    let val = match read_pct5d(input, &mut pos) {
        Some(v) => v,
        None => return Err(()),
    };
    
    if val < 0 || val > 1000 {
        return Err(());
    }
    
    Ok(val as u32)
}

pub fn increment_one(total: &mut u32) {
    *total += 1;
}

fn main() {
    // Read all stdin
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap_or_else(|_| {
        eprintln!("Failed to read input");
        std::process::exit(1);
    });
    
    // Trim trailing whitespace for parsing
    let trimmed = input.trim_end();
    
    let repetitions = match parse_repetitions(trimmed) {
        Ok(r) => r,
        Err(_) => {
            println!("invalid");
            std::process::exit(0);
        }
    };
    
    // Shared counter with Arc for cross-thread ownership
    let counter = Arc::new(Mutex::new(0u32));
    
    let mut handles = Vec::new();
    
    // Spawn 2 workers, each incrementing `repetitions` times
    for _ in 0..2 {
        let counter_clone = Arc::clone(&counter);
        let reps = repetitions;
        match thread::Builder::new().spawn(move || {
            for _ in 0..reps {
                let mut guard = counter_clone.lock().unwrap();
                increment_one(&mut guard);
            }
        }) {
            Ok(h) => handles.push(h),
            Err(_) => {
                eprint!("worker failed\n");
                std::process::exit(1);
            }
        }
    }
    
    // Join all workers
    for h in handles {
        match h.join() {
            Ok(_) => {}
            Err(_) => {
                eprint!("worker failed\n");
                std::process::exit(1);
            }
        }
    }
    
    let total = *counter.lock().unwrap();
    println!("{}", total);
}
