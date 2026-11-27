use std::io::Read;

#[cfg(test)]
use crate::runtime::{sync, thread};
#[cfg(not(test))]
use std::{sync, thread};

pub fn compute(input: u8) -> Vec<i64> {
    let n = input as usize;
    if n == 0 {
        // Spawn two threads to satisfy the requirement, but they do nothing.
        let producer = thread::spawn(move || {});
        let consumer = thread::spawn(move || {});
        producer.join().unwrap();
        consumer.join().unwrap();
        return Vec::new();
    }

    let queue = sync::Arc::new(sync::Mutex::new(std::collections::VecDeque::new()));
    let readable = sync::Arc::new(sync::Condvar::new());
    let writable = sync::Arc::new(sync::Condvar::new());
    let results = sync::Arc::new(sync::Mutex::new(Vec::new()));

    let producer_queue = queue.clone();
    let producer_readable = readable.clone();
    let producer_writable = writable.clone();
    let producer = thread::spawn(move || {
        for i in 1..=n {
            let mut guard = producer_queue.lock().unwrap();
            while guard.len() >= 2 {
                guard = producer_writable.wait(guard).unwrap();
            }
            guard.push_back(i as i64);
            producer_readable.notify_one();
        }
    });

    let consumer_queue = queue.clone();
    let consumer_readable = readable.clone();
    let consumer_writable = writable.clone();
    let consumer_results = results.clone();
    let consumer = thread::spawn(move || {
        for _ in 0..n {
            let mut guard = consumer_queue.lock().unwrap();
            while guard.is_empty() {
                guard = consumer_readable.wait(guard).unwrap();
            }
            let val = guard.pop_front().unwrap();
            consumer_writable.notify_one();
            let mut res = consumer_results.lock().unwrap();
            res.push(val);
        }
    });

    producer.join().unwrap();
    consumer.join().unwrap();

    let results = results.lock().unwrap();
    results.clone()
}

fn main() {
    let mut input = String::new();
    let mut stdin = std::io::stdin();
    match stdin.read_to_string(&mut input) {
        Ok(_) => {}
        Err(_) => {
            println!("invalid");
            return;
        }
    }

    let trimmed = input.trim();
    let parsed: Option<u8> = trimmed
        .parse::<i64>()
        .ok()
        .filter(|&v| (0..=8).contains(&v))
        .map(|v| v as u8);

    let n = match parsed {
        Some(n) => n,
        None => {
            println!("invalid");
            return;
        }
    };

    let result = compute(n);
    let joined = result
        .iter()
        .map(|v| v.to_string())
        .collect::<Vec<_>>()
        .join(" ");
    println!("{}", joined);
}
