use std::io::Read;
use std::io::{self, BufRead, Write};

pub fn fold_word_byte(byte: u8) -> Option<u8> {
    if byte.is_ascii_uppercase() {
        Some(byte.to_ascii_lowercase())
    } else if byte.is_ascii_lowercase() {
        Some(byte)
    } else {
        None
    }
}

fn add_word(entries: &mut [Option<(Vec<u8>, u64)>], word: &[u8]) -> bool {
    for entry in entries.iter_mut() {
        if let Some((existing_word, count)) = entry {
            if existing_word.as_slice() == word {
                if *count == u64::MAX {
                    return false;
                }
                *count += 1;
                return true;
            }
        }
    }
    
    for slot in entries.iter_mut() {
        if slot.is_none() {
            *slot = Some((word.to_vec(), 1));
            return true;
        }
    }
    
    false
}

fn main() {
    let stdin = io::stdin();
    let mut reader = stdin.lock();
    
    let mut entries: Vec<Option<(Vec<u8>, u64)>> = vec![None; 32];
    let mut current_word: Vec<u8> = Vec::with_capacity(31);
    
    let mut has_error = false;
    
    for result in reader.bytes() {
        match result {
            Ok(byte) => {
                match fold_word_byte(byte) {
                    Some(letter) => {
                        if current_word.len() >= 31 {
                            // Word length exceeds 31
                            print!("invalid\n");
                            return;
                        }
                        current_word.push(letter);
                    }
                    None => {
                        if !current_word.is_empty() {
                            if !add_word(&mut entries, &current_word) {
                                print!("invalid\n");
                                return;
                            }
                            current_word.clear();
                        }
                    }
                }
            }
            Err(_) => {
                has_error = true;
                break;
            }
        }
    }
    
    if has_error {
        eprint!("read failed\n");
        std::process::exit(1);
    }
    
    // Flush the last word if it's non-empty
    if !current_word.is_empty() {
        if !add_word(&mut entries, &current_word) {
            print!("invalid\n");
            return;
        }
        current_word.clear();
    }
    
    // Print results in first-seen order
    let stdout = io::stdout();
    let mut out = stdout.lock();
    
    for entry in entries.iter() {
        if let Some((word, count)) = entry {
            let word_str = String::from_utf8_lossy(word);
            writeln!(out, "{} {}", word_str, count).unwrap();
        }
    }
}
