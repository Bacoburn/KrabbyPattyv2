use std::io::{self, Read, Write};

fn main() -> io::Result<()> {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input)?;
    let mut pairs = input.as_slice();
    let mut output = io::stdout().lock();
    while !pairs.is_empty() {
        let mut left = [0; 14];
        let mut right = [0; 14];
        pairs.read_exact(&mut left)?;
        pairs.read_exact(&mut right)?;
        output.write_all(&xv6_candidate::namecmp(&left, &right).to_le_bytes())?;
    }
    output.flush()
}
