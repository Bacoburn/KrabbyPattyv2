use std::io::Read;
use std::io::{self, BufRead, Write};

pub fn chunk_sum(values: &[i32]) -> i64 {
    values.iter().map(|&v| v as i64).sum::<i64>()
}

fn main() {
    let stdin = io::stdin();
    let mut buf = stdin.lock();

    // Read all input as a string, then tokenize
    let mut input = String::new();
    match buf.read_to_string(&mut input) {
        Ok(_) => {}
        Err(_) => {
            println!("invalid");
            return;
        }
    }

    let tokens: Vec<&str> = input.split_whitespace().collect();

    if tokens.is_empty() {
        println!("invalid");
        return;
    }

    // Parse count
    let count: i32 = match tokens[0].parse::<i32>() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };

    if count < 0 || count > 64 {
        println!("invalid");
        return;
    }

    let count_usize = count as usize;

    // Parse values
    let mut values = Vec::with_capacity(count_usize);
    for i in 0..count_usize {
        let token_idx = 1 + i;
        if token_idx >= tokens.len() {
            println!("invalid");
            return;
        }
        match tokens[token_idx].parse::<i32>() {
            Ok(v) => values.push(v),
            Err(_) => {
                println!("invalid");
                return;
            }
        }
    }

    // Split into two chunks
    let middle = count_usize / 2;

    // Clone the data for each thread so they own their copies
    let chunk1 = values[..middle].to_vec();
    let chunk2 = values[middle..].to_vec();

    // Spawn two threads
    let handle1 = std::thread::spawn(move || {
        chunk_sum(&chunk1)
    });

    let handle2 = std::thread::spawn(move || {
        chunk_sum(&chunk2)
    });

    let (sum1, sum2) = match (handle1.join(), handle2.join()) {
        (Ok(s1), Ok(s2)) => (s1, s2),
        _ => {
            eprintln!("worker failed");
            std::process::exit(1);
        }
    };

    println!("{}", sum1 + sum2);
}
