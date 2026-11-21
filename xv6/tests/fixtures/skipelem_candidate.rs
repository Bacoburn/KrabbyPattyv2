use std::io::{self, Read, Write};

fn main() -> io::Result<()> {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input)?;
    let mut cases = input.as_slice();
    let mut output = io::stdout().lock();
    let mut case_number = 0;
    while !cases.is_empty() {
        case_number += 1;
        let mut size = [0];
        cases.read_exact(&mut size)?;
        let mut path = vec![0; size[0] as usize + 1];
        cases.read_exact(&mut path[..size[0] as usize])?;
        let mut name = [0xa5; 14];
        let offset = match xv6_candidate::skipelem(&path, &mut name) {
            Some(offset) if offset < path.len() && offset < 255 => offset as u8,
            Some(offset) => {
                return Err(io::Error::other(format!(
                    "case {case_number}: path bytes {path:?} including trailing NUL; \
                     returned Some({offset}), but the last valid index is {}",
                    path.len() - 1,
                )));
            }
            None => 255,
        };
        output.write_all(&[offset])?;
        output.write_all(&name)?;
    }
    output.flush()
}
