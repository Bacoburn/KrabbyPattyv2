pub fn dirlookup<F>(size: u32, name: &[u8; 14], mut read_entry: F)
    -> Result<Option<(u32, u16)>, ()>
where F: FnMut(u32) -> Option<(u16, [u8; 14])> {
  for off in (0..size).step_by(16) {
    match read_entry(off) {
      None => return Err(()),
      Some((inum, entry_name)) if inum != 0 => {
        if namecmp(name, &entry_name) == 0 {
          return Ok(Some((off, inum)));
        }
      }
      Some(_) => {}
    }
  }
  Ok(None)
}
