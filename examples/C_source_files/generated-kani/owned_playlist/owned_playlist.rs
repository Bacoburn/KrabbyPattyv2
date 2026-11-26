use std::io::Read;
use std::io::{self, BufRead, Write};

/// Remove and return the last track, or return None for an empty playlist.
pub fn take_track<T>(tracks: &mut Vec<T>) -> Option<T> {
    tracks.pop()
}

fn main() {
    let stdin = io::stdin();
    let mut reader = stdin.lock();
    let mut buf = String::new();

    // Read all input
    if let Err(_) = reader.read_to_string(&mut buf) {
        // Can't even read input
        return;
    }

    let tokens: Vec<&str> = buf.split_whitespace().collect();

    if tokens.is_empty() {
        // No count provided
        let mut out = io::stdout();
        let _ = writeln!(out, "invalid");
        return;
    }

    // Parse count
    let count_str = tokens[0];
    let count: i32 = match count_str.parse::<i32>() {
        Ok(c) => c,
        Err(_) => {
            let mut out = io::stdout();
            let _ = writeln!(out, "invalid");
            return;
        }
    };

    if count < 0 || count > 16 {
        let mut out = io::stdout();
        let _ = writeln!(out, "invalid");
        return;
    }

    let count = count as usize;

    // Read up to `count` titles
    let mut tracks: Vec<String> = Vec::new();
    let mut valid = true;
    let mut status = 0;

    let start = 1; // skip the count token
    let end = (start + count).min(tokens.len());

    for i in start..end {
        let title = tokens[i];
        // Each title must be at most 31 bytes
        if title.len() > 31 {
            valid = false;
            break;
        }
        tracks.push(String::from(title));
    }

    // Check if we got exactly `count` titles
    if tokens.len() < start + count {
        valid = false;
    }

    if valid && tracks.len() == count {
        // Print tracks in reverse order using take_track
        while let Some(track) = take_track(&mut tracks) {
            let mut out = io::stdout();
            let _ = writeln!(out, "{}", track);
        }
    } else if !valid {
        let mut out = io::stdout();
        let _ = writeln!(out, "invalid");
        status = 1;
    }

    if status == 1 {
        std::process::exit(1);
    }
}
