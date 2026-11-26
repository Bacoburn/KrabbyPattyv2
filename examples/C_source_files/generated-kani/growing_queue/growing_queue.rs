use std::io::{self, BufRead, Write};

pub fn enqueue(queue: &mut Vec<i32>, value: i32) -> bool {
    if queue.len() < 32 {
        queue.push(value);
        true
    } else {
        false
    }
}

fn main() {
    let stdin = io::stdin();
    let mut lock = stdin.lock();
    let mut line = String::new();

    match lock.read_line(&mut line) {
        Ok(0) => {
            // EOF / empty input
            let stdout = io::stdout();
            let mut out = stdout.lock();
            let _ = writeln!(out, "invalid");
            return;
        }
        Ok(_) => {}
        Err(_) => {
            let stdout = io::stdout();
            let mut out = stdout.lock();
            let _ = writeln!(out, "invalid");
            return;
        }
    }

    // Parse first token as i32 (C's scanf("%3d") accepts optional sign/digits).
    let requested: Option<i32> = {
        let t = line
            .split(|c: char| !c.is_ascii_digit() && c != '-' && c != '+')
            .next()
            .unwrap_or("");
        let t = t.trim();
        if t.is_empty() {
            None
        } else {
            match t.parse::<i32>() {
                Ok(v) => Some(v),
                Err(_) => None,
            }
        }
    };

    let requested = match requested {
        Some(v) if v >= 0 && v <= 32 => v as usize,
        _ => {
            let stdout = io::stdout();
            let mut out = stdout.lock();
            let _ = writeln!(out, "invalid");
            return;
        }
    };

    // Gather remaining tokens from the rest of line, then additional lines.
    let mut tokens: Vec<String> = Vec::new();
    // Split the current line: skip past the first token already consumed.
    // We just collect all whitespace-delimited tokens from the whole line,
    // and take from index 1 onward (the first token was `requested`).
    for tok in line
        .split(|c: char| c.is_whitespace())
        .map(str::to_owned)
        .filter(|s| !s.is_empty())
    {
        tokens.push(tok);
    }
    // tokens[0] is `requested`; the rest are data values.

    let mut queue: Vec<i32> = Vec::new();

    let mut idx = 1usize; // start after the requested token
    while queue.len() < requested {
        // Ensure we have enough tokens; read another line if needed.
        if idx >= tokens.len() {
            let mut buf = String::new();
            match lock.read_line(&mut buf) {
                Ok(0) => break, // EOF
                Ok(_) => {
                    for tok in buf
                        .split(|c: char| c.is_whitespace())
                        .map(str::to_owned)
                        .filter(|s| !s.is_empty())
                    {
                        tokens.push(tok);
                    }
                }
                Err(_) => break,
            }
        }
        if idx >= tokens.len() {
            // Ran out of tokens before reading `requested` values.
            let stdout = io::stdout();
            let mut out = stdout.lock();
            let _ = writeln!(out, "invalid");
            return;
        }
        let tok = &tokens[idx];
        idx += 1;
        let value: Option<i32> = tok.parse::<i32>().ok();
        match value {
            Some(v) => {
                let _ = enqueue(&mut queue, v);
            }
            None => {
                let stdout = io::stdout();
                let mut out = stdout.lock();
                let _ = writeln!(out, "invalid");
                return;
            }
        }
    }

    // Print space-separated values followed by a newline.
    let stdout = io::stdout();
    let mut out = stdout.lock();
    for (i, v) in queue.iter().enumerate() {
        if i > 0 {
            let _ = write!(out, " ");
        }
        let _ = write!(out, "{}", v);
    }
    let _ = writeln!(out);
}
