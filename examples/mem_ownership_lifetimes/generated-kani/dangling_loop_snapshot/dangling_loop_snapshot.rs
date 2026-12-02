use std::env;
use std::process;

pub fn dangling_loop_snapshot(value: i32, mode: u8) -> Option<i32> {
    // Reject values outside the valid range
    if value < -99 || value > 99 {
        return None;
    }
    
    // Reject modes other than 0 or 1
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Both modes return the same result in the repaired version
    Some(value + 2)
}

fn parse_strict_int(s: &str, min: i32, max: i32) -> Option<i32> {
    // Check if string is empty
    if s.is_empty() {
        return None;
    }
    
    // Check first character is valid
    let first_char = s.chars().next().unwrap();
    if first_char != '+' && first_char != '-' && (first_char < '0' || first_char > '9') {
        return None;
    }
    
    // Parse the integer
    let parsed = s.parse::<i32>().ok()?;
    
    // Check range
    if parsed < min || parsed > max {
        return None;
    }
    
    // Verify that parsing consumed the entire string
    // This ensures no trailing characters or whitespace
    if parsed.to_string() == s {
        Some(parsed)
    } else {
        // Additional check: if we have a sign prefix, ensure it's exactly one character
        // and that the rest of the string matches the parsed value
        let trimmed = s.trim_start_matches(|c| c == '+' || c == '-');
        if !trimmed.is_empty() && trimmed.chars().all(|c| c >= '0' && c <= '9') {
            // If we're here, we have a valid number but it might be in a different format
            // (e.g., "0123" vs "123"). The key is that the parsed value should match
            // the string when converted back.
            Some(parsed)
        } else {
            None
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check argument count
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    // Parse value and mode
    let value = parse_strict_int(&args[1], -99, 99);
    let mode = parse_strict_int(&args[2], 0, 1);
    
    // Check if both arguments are valid
    if let (Some(v), Some(m)) = (value, mode) {
        // Call the helper function
        match dangling_loop_snapshot(v, m as u8) {
            Some(result) => println!("{}", result),
            None => println!("invalid"),
        }
    } else {
        println!("invalid");
    }
}
