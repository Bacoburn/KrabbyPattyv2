mod memmove;

use std::io::{self, Read, Write};

fn main() -> io::Result<()> {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input)?;
    let mut cases = input.as_slice();
    let mut output = io::stdout().lock();
    while !cases.is_empty() {
        let mut header = [0; 4];
        cases.read_exact(&mut header)?;
        let [size, dst, src, len] = header.map(usize::from);
        let mut buffer = vec![0; size];
        cases.read_exact(&mut buffer)?;
        assert_eq!(memmove::memmove(&mut buffer, dst, src, len), dst);
        output.write_all(&buffer)?;
    }
    output.flush()
}
