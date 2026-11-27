//! Shared interfaces for generated TinyXXD modules.

use std::fs::File;
use std::io::{self, Write};

pub struct Format {
    /// Normalized width and group size. Plain mode accepts a width of zero.
    pub cols: usize,
    pub group: usize,
    /// The initial input position plus the display addend, with u64 wrapping.
    pub offset: u64,
    /// Negative means unlimited. Each formatter applies the C mode's limit.
    pub length: i64,
    pub uppercase: bool,
    pub decimal: bool,
    pub ascii: bool,
    pub color: bool,
    pub autoskip: bool,
}

impl Default for Format {
    fn default() -> Self {
        Self {
            cols: 16,
            group: 2,
            offset: 0,
            length: -1,
            uppercase: false,
            decimal: false,
            ascii: true,
            color: false,
            autoskip: false,
        }
    }
}

pub enum Destination<'a> {
    File(&'a mut File),
    Stream(&'a mut dyn Write),
}

impl Write for Destination<'_> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        match self {
            Self::File(file) => file.write(bytes),
            Self::Stream(stream) => stream.write(bytes),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        match self {
            Self::File(file) => file.flush(),
            Self::Stream(stream) => stream.flush(),
        }
    }
}

pub enum Reverse {
    Plain,
    Normal,
    Bits,
}

#[derive(Debug)]
pub enum Error {
    Input(io::Error),
    Output(io::Error),
    BackwardSeek,
    InvalidGroup,
}
