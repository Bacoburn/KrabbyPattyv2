use std::io::{self, Read, Write};

fn main() -> io::Result<()> {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input)?;
    let mut cases = input.as_slice();
    let mut output = io::stdout().lock();
    while !cases.is_empty() {
        let mut header = [0; 2];
        let mut name = [0; 14];
        cases.read_exact(&mut header)?;
        cases.read_exact(&mut name)?;
        let size = u32::from(header[0]) * 16;
        let (entries, remaining) = cases.split_at(size as usize);
        cases = remaining;
        let mut reads = 0u8;
        let mut unexpected_offset = false;
        let result = xv6_candidate::dirlookup(size, &name, |offset| {
            if offset != u32::from(reads) * 16 || offset >= size {
                unexpected_offset = true;
                return None;
            }
            reads += 1;
            if offset / 16 == u32::from(header[1]) {
                return None;
            }
            let entry = &entries[offset as usize..][..16];
            Some((u16::from_le_bytes([entry[0], entry[1]]),
                  entry[2..].try_into().unwrap()))
        });
        if unexpected_offset {
            return Err(io::Error::other("dirlookup read an unexpected directory offset"));
        }
        let (status, offset, inode) = match result {
            Ok(Some((offset, inode))) if offset < size => (1, offset as u8, inode),
            Ok(Some(_)) => return Err(io::Error::other("dirlookup returned an invalid offset")),
            Ok(None) => (0, 255, 0),
            Err(()) => (2, 255, 0),
        };
        let [low, high] = inode.to_le_bytes();
        output.write_all(&[status, offset, low, high, reads])?;
    }
    output.flush()
}
