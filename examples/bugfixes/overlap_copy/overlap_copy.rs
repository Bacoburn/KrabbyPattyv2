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
    let (Some(shift),) = (next(),) else {
        println!("invalid");
        return;
    };
    if !(0..=2).contains(&shift) {
        println!("invalid");
        return;
    }
    let mut bytes = [1, 2, 3, 4, 5];
    bytes.copy_within(..3, shift as usize);
    println!("{} {} {} {} {}", bytes[0], bytes[1], bytes[2], bytes[3], bytes[4]);
}
