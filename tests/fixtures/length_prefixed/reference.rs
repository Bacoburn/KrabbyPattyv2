use std::io::Read;

pub fn frame_stats(input: &[u8]) -> Option<(usize, u32)> {
    let (&size, rest) = input.split_first()?;
    let size = usize::from(size);
    if size > 8 || rest.len() < size {
        return None;
    }
    let total: u32 = rest[..size].iter().map(|byte| u32::from(*byte)).sum();
    Some((size, total))
}

fn main() {
    let mut input = Vec::new();
    if std::io::stdin().read_to_end(&mut input).is_err() {
        println!("invalid");
        return;
    }
    match frame_stats(&input) {
        Some((size, total)) => println!("{} {}", size, total),
        None => println!("invalid"),
    }
}
