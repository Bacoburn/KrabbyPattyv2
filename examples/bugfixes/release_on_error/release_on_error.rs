use std::{cell::Cell, io};

struct Scratch<'a> {
    bytes: Vec<u8>,
    live_buffers: &'a Cell<u32>,
}

impl<'a> Scratch<'a> {
    fn new(live_buffers: &'a Cell<u32>) -> Self {
        let bytes = Vec::with_capacity(16);
        live_buffers.set(live_buffers.get() + 1);
        Self { bytes, live_buffers }
    }
}

impl Drop for Scratch<'_> {
    fn drop(&mut self) {
        self.live_buffers.set(self.live_buffers.get() - 1);
    }
}

fn import_row(accepted: bool, live_buffers: &Cell<u32>) -> Result<(), ()> {
    let mut scratch = Scratch::new(live_buffers);
    if !accepted {
        return Err(());
    }
    scratch.bytes.extend_from_slice(b"accepted");
    println!("{}", String::from_utf8_lossy(&scratch.bytes));
    Ok(())
}

fn main() {
    let mut input = String::new();
    if io::stdin().read_line(&mut input).is_err() {
        println!("invalid");
        return;
    }
    let accepted = match input.trim() {
        "0" => false,
        "1" => true,
        _ => {
            println!("invalid");
            return;
        }
    };
    let live_buffers = Cell::new(0);
    if import_row(accepted, &live_buffers).is_err() {
        println!("rejected");
    }
    println!("live buffers: {}", live_buffers.get());
}
