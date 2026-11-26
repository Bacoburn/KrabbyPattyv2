use std::io::{self, BufRead, Read, Write};

pub fn valid_second_byte(lead: u8, next: u8) -> bool {
    if !(0xC2..=0xF4).contains(&lead) {
        return false;
    }
    match lead {
        0xC2..=0xDF => (0x80..=0xBF).contains(&next),
        0xE0 => (0xA0..=0xBF).contains(&next),
        0xE1..=0xEC | 0xEE..=0xEF => (0x80..=0xBF).contains(&next),
        0xED => (0x80..=0x9F).contains(&next),
        0xF0 => (0x90..=0xBF).contains(&next),
        0xF1..=0xF3 => (0x80..=0xBF).contains(&next),
        0xF4 => (0x80..=0x8F).contains(&next),
        _ => false,
    }
}

fn read_one_byte(input: &mut impl Read) -> Result<u8, io::Error> {
    let mut buf = [0u8; 1];
    let n = input.read(&mut buf)?;
    if n == 0 {
        Err(io::Error::new(io::ErrorKind::UnexpectedEof, "unexpected end of file"))
    } else {
        Ok(buf[0])
    }
}

fn read_scalar(lead: u8, input: &mut impl Read) -> Result<bool, io::Error> {
    if lead <= 0x7F {
        return Ok(true);
    }

    let (remaining, mut scalar, minimum) = if (0xC2..=0xDF).contains(&lead) {
        (1u32, (lead & 0x1F) as u32, 0x80u32)
    } else if (0xE0..=0xEF).contains(&lead) {
        (2u32, (lead & 0x0F) as u32, 0x800u32)
    } else if (0xF0..=0xF4).contains(&lead) {
        (3u32, (lead & 0x07) as u32, 0x10000u32)
    } else {
        return Ok(false);
    };

    for i in 0..remaining {
        let byte = read_one_byte(input)?;
        if i == 0 {
            if !valid_second_byte(lead, byte) {
                return Ok(false);
            }
        } else {
            if !(0x80..=0xBF).contains(&byte) {
                return Ok(false);
            }
        }
        scalar = (scalar << 6) | (byte & 0x3F) as u32;
    }

    Ok(scalar >= minimum && scalar <= 0x10FFFF && !(0xD800..=0xDFFF).contains(&scalar))
}

fn main() {
    let stdin = io::stdin();
    let mut input = stdin.lock();
    let mut count: usize = 0;
    
    loop {
        match read_one_byte(&mut input) {
            Ok(lead) => {
                match read_scalar(lead, &mut input) {
                    Ok(true) => {
                        if count == usize::MAX {
                            let mut stderr = io::stderr();
                            let _ = stderr.write_all(b"count overflow\n");
                            std::process::exit(1);
                        }
                        count += 1;
                    }
                    Ok(false) => {
                        let mut stdout = io::stdout();
                        let _ = stdout.write_all(b"invalid\n");
                        std::process::exit(0);
                    }
                    Err(_) => {
                        let mut stderr = io::stderr();
                        let _ = stderr.write_all(b"read failed\n");
                        std::process::exit(1);
                    }
                }
            }
            Err(ref e) if e.kind() == io::ErrorKind::UnexpectedEof => {
                break;
            }
            Err(_) => {
                let mut stderr = io::stderr();
                let _ = stderr.write_all(b"read failed\n");
                std::process::exit(1);
            }
        }
    }
    
    let mut stdout = io::stdout();
    let _ = writeln!(stdout, "{}", count);
}
