use std::io;

fn main() {
    let mut input = String::new();
    if !matches!(io::stdin().read_line(&mut input), Ok(bytes) if bytes > 0) {
        println!("invalid");
        return;
    }
    let input = input.trim_end_matches(['\r', '\n']);
    if input.len() >= 8 {
        println!("invalid");
        return;
    }
    let mut field = String::from("old-tag");
    field.clear();
    field.push_str(input);
    println!("{field}");
}
