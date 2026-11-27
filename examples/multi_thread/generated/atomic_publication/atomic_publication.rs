use std::io::{self, Read, Write};
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};

#[cfg(test)]
use crate::runtime::{sync, thread};
#[cfg(not(test))]
use std::{sync, thread};

use sync::atomic::{AtomicI64, Ordering as AOrdering};

pub fn compute(input: u8) -> Vec<i64> {
    let expected: i32 = 50 + input as i32;
    let payload = sync::Arc::new(AtomicI32::new(-1));
    let ready = sync::Arc::new(AtomicBool::new(false));
    let reader_result = sync::Arc::new(sync::Mutex::new(0i64));

    let payload_clone = payload.clone();
    let ready_clone = ready.clone();
    let publisher = thread::spawn(move || {
        payload_clone.store(expected, Ordering::Relaxed);
        ready_clone.store(true, Ordering::Release);
    });

    let reader_result_clone = reader_result.clone();
    let reader_payload = payload.clone();
    let reader_ready = ready.clone();
    let reader = thread::spawn(move || {
        let is_ready = reader_ready.load(Ordering::Acquire);
        let result: i64 = if !is_ready {
            1
        } else {
            let val = reader_payload.load(Ordering::Relaxed);
            if val == expected {
                1
            } else {
                0
            }
        };
        *reader_result_clone.lock().unwrap() = result;
    });

    let _ = publisher.join();
    let reader_val = reader
        .join()
        .map(|_| *reader_result.lock().unwrap())
        .unwrap_or(0);
    let final_payload = payload.load(Ordering::Relaxed);

    vec![final_payload as i64, reader_val]
}

fn main() {
    let mut input = String::new();
    let stdin = io::stdin();
    let mut handle = stdin.lock();
    if let Err(_) = handle.read_to_string(&mut input) {
        println!("invalid");
        return;
    }

    let trimmed = input.trim();
    let n: u8 = match trimmed.parse::<u8>() {
        Ok(val) if val <= 8 => val,
        _ => {
            println!("invalid");
            return;
        }
    };

    let result = compute(n);
    let mut out = String::new();
    for (i, val) in result.iter().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        out.push_str(&val.to_string());
    }
    out.push('\n');
    io::stdout().write_all(out.as_bytes()).expect("failed to write");
}
