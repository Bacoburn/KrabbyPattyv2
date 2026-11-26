use std::io::{self, BufRead, Write};

pub fn stack_step(stack: &mut Vec<i32>, push: Option<i32>) -> Option<i32> {
    match push {
        Some(value) => {
            stack.push(value);
            None
        }
        None => stack.pop(),
    }
}

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock();

    let mut stack: Vec<i32> = Vec::new();
    let mut status: i32 = 0;

    let mut buffer = String::new();
    loop {
        buffer.clear();
        match lines.read_line(&mut buffer) {
            Ok(0) => break,
            Ok(_) => {}
            Err(_) => {
                status = 1;
                break;
            }
        }

        let line = buffer.trim();
        if line.is_empty() {
            continue;
        }

        // Parse the command
        let mut parts = line.split_whitespace();
        let command = match parts.next() {
            Some(cmd) => cmd.to_string(),
            None => continue,
        };

        match command.as_str() {
            "push" => {
                let value_str = match parts.next() {
                    Some(v) => v,
                    None => {
                        println!("invalid");
                        status = 1;
                        break;
                    }
                };
                match value_str.parse::<i32>() {
                    Ok(value) => {
                        let _ = stack_step(&mut stack, Some(value));
                    }
                    Err(_) => {
                        println!("invalid");
                        status = 1;
                        break;
                    }
                }
            }
            "pop" => {
                match stack_step(&mut stack, None) {
                    Some(value) => {
                        println!("{}", value);
                    }
                    None => {
                        println!("empty");
                    }
                }
            }
            _ => {
                println!("invalid");
                status = 1;
                break;
            }
        }
    }

    std::process::exit(status);
}
