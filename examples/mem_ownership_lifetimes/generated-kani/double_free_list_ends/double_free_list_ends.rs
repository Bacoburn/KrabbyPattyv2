use std::env;

#[derive(Debug)]
struct Node {
    value: i32,
    next_index: Option<usize>,
}

pub fn double_free_list_ends(value: i32, mode: u8) -> Option<i32> {
    // Range checks as per contract
    if value < -99 || value > 99 || mode > 1 {
        return None;
    }

    let mut nodes = Vec::with_capacity(2);
    
    // Allocate first node
    let head_idx = nodes.len();
    nodes.push(Node {
        value,
        next_index: None,
    });

    // 'last' points to the same node as 'first' initially
    let mut tail_idx = head_idx;

    if mode == 0 {
        // Allocate last node
        let new_tail_idx = nodes.len();
        nodes.push(Node {
            value: value.checked_add(1)?, // Use checked_add for safety
            next_index: None,
        });
        
        // Link first->next = last
        nodes[head_idx].next_index = Some(new_tail_idx);
        tail_idx = new_tail_idx;
    }

    // Compute result: first->value
    let mut result = nodes[head_idx].value;

    // If first has a next, add last->value
    // In C: if (first->next != NULL) { result += last->value; }
    if let Some(next_idx) = nodes[head_idx].next_index {
        // This corresponds to the 'last' node.
        result = result.checked_add(nodes[next_idx].value)?;
    }

    // "Free" simulation: In Rust, `nodes` is dropped here automatically.
    // The contract implies a double-free scenario exists in C.
    // In Safe Rust, we cannot perform a double free. 
    // We simply return the computed result.
    
    Some(result)
}

fn parse_arg(text: &str, minimum: i32, maximum: i32) -> Option<i32> {
    if text.is_empty() {
        return None;
    }

    let (sign, digits) = if text.starts_with('+') || text.starts_with('-') {
        if text.len() < 2 {
            return None;
        }
        let sign_char = text.chars().next().unwrap();
        let digit_chars = &text[1..];
        (if sign_char == '-' { -1 } else { 1 }, digit_chars)
    } else {
        (1, text)
    };

    let mut value: i64 = 0;
    for c in digits.chars() {
        if !c.is_ascii_digit() {
            return None;
        }
        value = value.checked_mul(10)?.checked_add((c as u8 - b'0') as i64)?;
    }

    let final_value = value * sign as i64;
    
    if final_value < minimum as i64 || final_value > maximum as i64 {
        return None;
    }
    
    Some(final_value as i32)
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    
    if args.len() != 2 {
        println!("invalid");
        return;
    }

    let value = match parse_arg(&args[0], -99, 99) {
        Some(v) => v,
        None => {
            println!("invalid");
            return;
        }
    };

    let mode = match parse_arg(&args[1], 0, 1) {
        Some(m) => m as u8,
        None => {
            println!("invalid");
            return;
        }
    };

    match double_free_list_ends(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("invalid"),
    }
}
