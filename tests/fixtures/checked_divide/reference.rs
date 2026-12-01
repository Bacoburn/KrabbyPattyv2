use std::io::Read;

pub fn checked_div_rem(a: i32, b: i32) -> Option<(i32, i32)> {
    let quotient = a.checked_div(b)?;
    let remainder = a.checked_rem(b)?;
    Some((quotient, remainder))
}

fn main() {
    let mut input = String::new();
    if std::io::stdin().read_to_string(&mut input).is_err() {
        println!("invalid");
        return;
    }
    let mut tokens = input.split_whitespace();
    let operands = match (tokens.next(), tokens.next()) {
        (Some(a), Some(b)) => (a.parse::<i32>(), b.parse::<i32>()),
        _ => {
            println!("invalid");
            return;
        }
    };
    let (a, b) = match operands {
        (Ok(a), Ok(b)) => (a, b),
        _ => {
            println!("invalid");
            return;
        }
    };
    match checked_div_rem(a, b) {
        Some((q, r)) => println!("{} {}", q, r),
        None => println!("undefined"),
    }
}
