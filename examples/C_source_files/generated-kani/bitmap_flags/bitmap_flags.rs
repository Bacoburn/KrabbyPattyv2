use std::io::Read;
use std::io::{self, BufRead, Write};

pub fn update_flags(bits: u64, id: i32, add: bool) -> Option<u64> {
    if id < 0 || id > 63 {
        return None;
    }
    let bit = 1u64 << id;
    if add {
        Some(bits | bit)
    } else {
        Some(bits & !bit)
    }
}

fn main() {
    let stdin = io::stdin();
    let mut buf = io::BufReader::new(stdin.lock());
    let mut input = String::new();
    
    if let Err(_) = buf.read_to_string(&mut input) {
        // If we can't read any input, print "invalid" like C would on scanf failure
        let stdout = io::stdout();
        let mut handle = stdout.lock();
        let _ = handle.write_all(b"invalid\n");
        return;
    }
    
    let tokens: Vec<&str> = input.split_whitespace().collect();
    
    if tokens.is_empty() {
        let stdout = io::stdout();
        let mut handle = stdout.lock();
        let _ = handle.write_all(b"invalid\n");
        return;
    }
    
    // Parse the first token as operations count
    let ops_str = tokens[0];
    let operations: i32 = match ops_str.parse::<i32>() {
        Ok(v) => v,
        Err(_) => {
            let stdout = io::stdout();
            let mut handle = stdout.lock();
            let _ = handle.write_all(b"invalid\n");
            return;
        }
    };
    
    if operations < 0 || operations > 128 {
        let stdout = io::stdout();
        let mut handle = stdout.lock();
        let _ = handle.write_all(b"invalid\n");
        return;
    }
    
    let mut flags: u64 = 0;
    let mut token_idx = 1;
    
    for _ in 0..operations {
        if token_idx + 1 >= tokens.len() {
            let stdout = io::stdout();
            let mut handle = stdout.lock();
            let _ = handle.write_all(b"invalid\n");
            return;
        }
        
        let command = tokens[token_idx];
        let id_str = tokens[token_idx + 1];
        token_idx += 2;
        
        let id: i32 = match id_str.parse::<i32>() {
            Ok(v) => v,
            Err(_) => {
                let stdout = io::stdout();
                let mut handle = stdout.lock();
                let _ = handle.write_all(b"invalid\n");
                return;
            }
        };
        
        if id < 0 || id >= 64 {
            let stdout = io::stdout();
            let mut handle = stdout.lock();
            let _ = handle.write_all(b"invalid\n");
            return;
        }
        
        let add = if command == "add" {
            true
        } else if command == "remove" {
            false
        } else {
            let stdout = io::stdout();
            let mut handle = stdout.lock();
            let _ = handle.write_all(b"invalid\n");
            return;
        };
        
        match update_flags(flags, id, add) {
            Some(new_flags) => {
                flags = new_flags;
            }
            None => {
                let stdout = io::stdout();
                let mut handle = stdout.lock();
                let _ = handle.write_all(b"invalid\n");
                return;
            }
        }
    }
    
    // Print remaining IDs in ascending order
    let stdout = io::stdout();
    let mut handle = stdout.lock();
    
    let mut first = true;
    for id in 0..64 {
        if flags & (1u64 << id) != 0 {
            if first {
                first = false;
            } else {
                let _ = handle.write_all(b" ");
            }
            let _ = handle.write_all(format!("{}", id).as_bytes());
        }
    }
    let _ = handle.write_all(b"\n");
}
