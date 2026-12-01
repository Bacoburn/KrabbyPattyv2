use std::io::{self, Read};

pub fn update_flags(bits: u64, id: i32, add: bool) -> Option<u64> {
    if !(0..64).contains(&id) {
        return None;
    }
    let bit = 1u64 << id;
    Some(if add { bits | bit } else { bits & !bit })
}

fn main() {
    let mut input = String::new();
    if io::stdin().read_to_string(&mut input).is_err() {
        println!("invalid");
        return;
    }
    let mut fields = input.split_whitespace();

    let operations = match fields.next().and_then(|token| token.parse::<i32>().ok()) {
        Some(value) if (0..=128).contains(&value) => value,
        _ => {
            println!("invalid");
            return;
        }
    };

    let mut bits = 0u64;
    for _ in 0..operations {
        let command = match fields.next() {
            Some(token) => token,
            None => {
                println!("invalid");
                return;
            }
        };
        let id = match fields.next().and_then(|token| token.parse::<i32>().ok()) {
            Some(value) => value,
            None => {
                println!("invalid");
                return;
            }
        };
        let add = match command {
            "add" => true,
            "remove" => false,
            _ => {
                println!("invalid");
                return;
            }
        };
        bits = match update_flags(bits, id, add) {
            Some(updated) => updated,
            None => {
                println!("invalid");
                return;
            }
        };
    }

    let mut separator = "";
    for id in 0..64 {
        if bits & (1u64 << id) != 0 {
            print!("{separator}{id}");
            separator = " ";
        }
    }
    println!();
}
