use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    if io::stdin().read_to_string(&mut input).is_err() {
        println!("invalid");
        return;
    }
    let mut fields = input.split_whitespace();
    let mut next = || {
        let value = fields.next()?.parse::<i64>().ok()?;
        (-1_000_000_000..=1_000_000_000).contains(&value).then_some(value)
    };
    let (Some(received),) = (next(),) else {
        println!("invalid");
        return;
    };
    let buffer = [10, 20, 90, 91];
    let Some(data) = usize::try_from(received).ok().and_then(|n| buffer.get(..n)) else {
        println!("invalid");
        return;
    };
    println!("{}", data.iter().sum::<i32>());
}
