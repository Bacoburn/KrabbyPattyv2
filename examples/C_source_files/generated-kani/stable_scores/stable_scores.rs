use std::io::BufRead;
use std::cmp::Ordering;

/// Compare two records: higher score first; for equal scores, ascending original index.
/// Uses checked comparison to avoid overflow.
pub fn score_order(left: i32, left_order: usize, right: i32, right_order: usize) -> std::cmp::Ordering {
    // Sort by descending score
    match right.cmp(&left) {
        Ordering::Equal => {}
        ord => return ord,
    }
    // For equal scores, sort by ascending original index
    left_order.cmp(&right_order)
}

fn parse_count(input: &str) -> Option<usize> {
    // C scanf("%3d") reads up to 3 digits (plus optional sign) as an integer.
    // We need to mimic: read the token, parse as i32, check range [0, 32].
    // The %3d format means at most 3 digits of magnitude, so the value fits in i32.
    
    // We need to extract the first token (whitespace-delimited) and parse it.
    let tokens: Vec<&str> = input.split_whitespace().collect();
    if tokens.is_empty() {
        return None;
    }
    let token = tokens[0];
    
    // Parse as i32
    let val: i32 = match token.parse::<i32>() {
        Ok(v) => v,
        Err(_) => return None,
    };
    
    if val < 0 || val > 32 {
        return None;
    }
    
    Some(val as usize)
}

fn main() {
    use std::io::Read;
    let mut input = String::new();
    match std::io::stdin().lock().read_to_string(&mut input) {
        Ok(_) => {}
        Err(_) => {
            println!("invalid");
            return;
        }
    }
    
    // Tokenize the entire input
    let tokens: Vec<&str> = input.split_whitespace().collect();
    
    // First token is the count
    if tokens.is_empty() {
        println!("invalid");
        return;
    }
    
    let count_token = tokens[0];
    let count: i32 = match count_token.parse::<i32>() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    if count < 0 || count > 32 {
        println!("invalid");
        return;
    }
    
    let count_usize = count as usize;
    
    // Parse name/score pairs
    // Starting from index 1 in tokens
    let mut records: Vec<(String, i32, usize)> = Vec::new();
    
    let mut idx = 1;
    for i in 0..count_usize {
        // Need two tokens: name and score
        if idx >= tokens.len() {
            println!("invalid");
            return;
        }
        let name = tokens[idx].to_string();
        idx += 1;
        
        if idx >= tokens.len() {
            println!("invalid");
            return;
        }
        let score_str = tokens[idx];
        idx += 1;
        
        let score: i32 = match score_str.parse::<i32>() {
            Ok(v) => v,
            Err(_) => {
                println!("invalid");
                return;
            }
        };
        
        records.push((name, score, i));
    }
    
    // Sort using score_order
    records.sort_by(|a, b| score_order(a.1, a.2, b.1, b.2));
    
    // Print results
    for record in &records {
        println!("{} {}", record.0, record.1);
    }
}
