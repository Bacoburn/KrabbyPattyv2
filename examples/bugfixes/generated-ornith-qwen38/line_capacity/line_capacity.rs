use std::io::{self, Read, Write, StdinLock};

fn main() {
    let stdin = io::stdin();
    let mut lock = stdin.lock();

    // Read bytes one at a time until we see a newline or EOF.
    // This mimics fgets: reads up to and including a newline, or until EOF.
    let mut buf: Vec<u8> = Vec::new();

    loop {
        let mut byte = [0u8; 1];
        match lock.read(&mut byte) {
            Ok(0) => break, // EOF
            Ok(_) => {
                let b = byte[0];
                buf.push(b);
                if b == b'\n' {
                    break;
                }
            }
            Err(ref e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(_) => break,
        }
    }

    // If we read nothing, emit nothing (matches fgets returning NULL on empty input)
    if buf.is_empty() {
        return;
    }

    let stdout = io::stdout();
    let mut out = StdoutLock::new(stdout.lock());
    let _ = out.write_all(&buf);
    let _ = out.flush();
}

struct StdoutLock<W> {
    inner: W,
}

impl<W: Write> StdoutLock<W> {
    fn new(inner: W) -> Self {
        StdoutLock { inner }
    }
}

impl<W: Write> Write for StdoutLock<W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.inner.write(buf)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}
