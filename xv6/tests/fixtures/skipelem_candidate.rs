use std::io::{self, Read, Write};

fn main() -> io::Result<()> {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input)?;
    let mut cases = input.as_slice();
    let mut output = io::stdout().lock();
    while !cases.is_empty() {
        let mut size = [0];
        cases.read_exact(&mut size)?;
        let mut path = vec![0; size[0] as usize + 1];
        cases.read_exact(&mut path[..size[0] as usize])?;
        let mut name = [0xa5; 14];
        let offset = match xv6_candidate::skipelem(&path, &mut name) {
            Some(offset) if offset < path.len() && offset < 255 => offset as u8,
            Some(_) => return Err(io::Error::other("returned offset outside the path")),
            None => 255,
        };
        output.write_all(&[offset])?;
        output.write_all(&name)?;
    }
    output.flush()
}
