#[cfg(test)]
use crate::runtime::{sync, thread};
#[cfg(not(test))]
use std::{sync, thread};
use std::io::{self, BufRead, Write};

pub fn compute(input: u8) -> Vec<i64> {
    let n = input as usize;
    let result = vec![0i64; n];
    let shared = sync::Arc::new(sync::Mutex::new((0usize, result)));

    let mut handles = Vec::with_capacity(3);
    for _ in 0..3 {
        let s = sync::Arc::clone(&shared);
        let h = thread::spawn(move || {
            loop {
                let mut lock = s.lock().unwrap();
                let (cursor, vec) = &mut *lock;
                if *cursor >= n {
                    return;
                }
                let idx = *cursor;
                *cursor += 1;
                drop(lock);
                let sq = (idx as i64).checked_mul(idx as i64).unwrap_or(0);
                let mut lock = s.lock().unwrap();
                let (cursor, vec) = &mut *lock;
                if idx < vec.len() {
                    vec[idx] = sq;
                }
                let _ = cursor;
            }
        });
        handles.push(h);
    }

    for h in handles {
        let _ = h.join();
    }

    let mut lock = shared.lock().unwrap();
    let (cursor, vec) = &mut *lock;
    let _ = cursor;
    vec.clone()
}

fn main() {
    let stdin = io::stdin();
    let mut line = String::new();
    match stdin.lock().read_line(&mut line) {
        Ok(_) => {}
        Err(_) => {
            let mut out = io::stdout();
            let _ = out.write_all(b"invalid\n");
            let _ = out.flush();
            return;
        }
    }

    let trimmed = line.trim();
    let n = match trimmed.parse::<i32>() {
        Ok(v) => v,
        Err(_) => {
            let mut out = io::stdout();
            let _ = out.write_all(b"invalid\n");
            let _ = out.flush();
            return;
        }
    };

    if n < 0 || n > 8 {
        let mut out = io::stdout();
        let _ = out.write_all(b"invalid\n");
        let _ = out.flush();
        return;
    }

    let input = n as u8;
    let result = compute(input);

    let mut out = io::stdout();
    for (i, val) in result.iter().enumerate() {
        if i > 0 {
            let _ = out.write_all(b" ");
        }
        let _ = writeln!(out, "{}", val);
    }
    if result.is_empty() {
        let _ = out.write_all(b"\n");
    }
    let _ = out.flush();
}
