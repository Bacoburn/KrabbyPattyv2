use std::io::Read;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

pub fn claim_square(
    next: &std::sync::atomic::AtomicUsize,
    count: usize,
) -> Option<(usize, usize)> {
    let index = next.fetch_add(1, Ordering::Relaxed);
    if index < count {
        Some((index, index * index))
    } else {
        None
    }
}

fn main() {
    // Read all of stdin and parse the first integer.
    let mut input = String::new();
    if std::io::stdin().read_to_string(&mut input).is_err() {
        println!("invalid");
        return;
    }

    // Parse an integer from the input (similar to scanf %3d which reads up to 3 digits,
    // but we handle the general case: read an optional sign followed by digits).
    let trimmed = input.trim();
    let mut chars = trimmed.chars().peekable();

    // Skip leading whitespace
    while let Some(&c) = chars.peek() {
        if c.is_whitespace() {
            chars.next();
        } else {
            break;
        }
    }

    // Parse optional sign
    let negative = match chars.peek() {
        Some('-') => {
            chars.next();
            true
        }
        Some('+') => {
            chars.next();
            false
        }
        _ => false,
    };

    // Read digits (up to 3 as per %3d format)
    let mut digits = String::new();
    while let Some(&c) = chars.peek() {
        if c.is_ascii_digit() {
            digits.push(c);
            chars.next();
            if digits.len() >= 3 {
                break;
            }
        } else {
            break;
        }
    }

    if digits.is_empty() {
        println!("invalid");
        return;
    }

    let num: i64 = match digits.parse::<i64>() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };

    let count_val: i64 = if negative { -num } else { num };

    if count_val < 0 || count_val > 32 {
        println!("invalid");
        return;
    }

    let count = count_val as usize;

    // Set up shared state
    let next = Arc::new(AtomicUsize::new(0));
    let squares: Arc<std::sync::Mutex<Vec<Option<(usize, usize)>>>> =
        Arc::new(std::sync::Mutex::new(vec![None; count]));

    // Launch three workers
    let mut handles: Vec<std::thread::JoinHandle<()>> = Vec::new();
    let mut start_ok = true;

    for _ in 0..3 {
        let next_clone = Arc::clone(&next);
        let squares_clone = Arc::clone(&squares);
        let count_clone = count;

        let handle = std::thread::Builder::new().spawn(move || {
            loop {
                match claim_square(&next_clone, count_clone) {
                    Some((index, value)) => {
                        let mut sq = squares_clone.lock().unwrap();
                        sq[index] = Some((index, value));
                    }
                    None => break,
                }
            }
        });

        match handle {
            Ok(h) => {
                handles.push(h);
            }
            Err(_) => {
                start_ok = false;
                break;
            }
        }
    }

    if !start_ok {
        // Join existing threads before exiting
        for h in handles {
            let _ = h.join();
        }
        eprintln!("worker failed");
        return;
    }

    // Join all workers
    for handle in handles {
        if handle.join().is_err() {
            eprintln!("worker failed");
            return;
        }
    }

    // Print results in index order
    let sq = squares.lock().unwrap();
    let mut first = true;
    for i in 0..count {
        if let Some((_, value)) = sq[i] {
            if first {
                print!("{}", value);
                first = false;
            } else {
                print!(" {}", value);
            }
        }
    }
    println!();
}
