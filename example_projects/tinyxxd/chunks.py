"""TinyXXD function groups, module interfaces, and independent check inputs."""

from dataclasses import dataclass
import json
import re

from translator import TranslationError


@dataclass(frozen=True)
class Chunk:
    name: str
    functions: tuple
    interface: str
    notes: str


FORMATTER = "pub fn render(input: &mut dyn BufRead, output: &mut dyn Write, options: &Format) -> Result<(), Error>"
INCLUDE = (
    "pub fn render(input: &mut dyn BufRead, output: &mut dyn Write, options: &Format, "
    "name: Option<&[u8]>, bits: bool, capitalize: bool, terminate_nul: bool) -> Result<(), Error>"
)
DECODER = (
    "pub fn decode(input: &mut dyn BufRead, output: &mut Destination<'_>, "
    "mode: Reverse, cols: usize, base: i64) -> Result<(), Error>"
)
READ_WRITE = ("getc_or_die", "putc_or_die", "fputs_or_die")
ROW_HELPERS = ("print_or_suppress_zero_line", "write_hex_byte", "format_hex_address")
COLOR_HELPERS = ("set_color", "clear_color", "ebcdic_char_color", "ascii_char_color", "update_color_state")
CHUNKS = (
    Chunk("plain", (*READ_WRITE, "hex_postscript"), FORMATTER,
          "Implement the forward hex dump. The CLI handles column validation and calls reverse::decode "
          "for -r. Preserve the newline for an empty unwrapped dump and the absence of an extra "
          "newline after a complete wrapped row."),
    Chunk("reverse", (*READ_WRITE, "fflush_or_die", "fclose_or_die", "skip_to_eol_or_die",
                      "fflush_fseek_and_putc", "decode_hex_stream_postscript",
                      "decode_hex_stream_normal", "decode_hex_stream_bits"), DECODER,
          "Implement all three decoders. The CLI positions input at the point where each C decoder "
          "begins reading after rewind. Decode bit rows according to the source's sequential writes. "
          "Plain and normal modes seek on Destination::File where possible, fill forward gaps on "
          "streams, and report backwards stream seeks with Error::BackwardSeek. Preserve existing "
          "file bytes outside patches. Convert parsed offsets with the source's wrapping semantics. "
          "The CLI owns the file and its closing. Flush writes before a seek and on success."),
    Chunk("include", (*READ_WRITE, "print_varname", "hex_cinclude", "hex_cinclude_bits"), INCLUDE,
          "Implement hex and binary C initializers. The caller supplies the chosen raw variable name "
          "or None for anonymous output. Preserve digit prefixes, identifier cleanup, line breaks, "
          "capitalization and the original byte count when a NUL initializer is appended."),
    Chunk("normal", (*READ_WRITE, *ROW_HELPERS, *COLOR_HELPERS, "hex_normal_color", "hex_normal_nocolor"),
          FORMATTER, "Implement forward normal hex. Keep the colored and uncolored row layouts, "
          "group separation and padding, ASCII/EBCDIC display, and the autoskip state machine. "
          "Treat reverse and column validation as CLI responsibilities."),
    Chunk("bits", (*READ_WRITE, *ROW_HELPERS, *COLOR_HELPERS, "hex_bits_ascii", "hex_bits_ebcdic",
                   "print_bits_line_color", "hex_bits_color"), FORMATTER,
          "Implement forward binary dumps. Check each path's grouping, padding, color resets, "
          "EBCDIC rendering and address formatting. Trace the actual finite-length loop condition "
          "in hex_bits_ascii, which differs from the EBCDIC and colored paths."),
    Chunk("little_endian", (*READ_WRITE, *ROW_HELPERS, *COLOR_HELPERS, "hex_littleendian"), FORMATTER,
          "Implement the forward little-endian dump including padding of incomplete groups and the "
          "original byte order in the display column. Apply Error::InvalidGroup where the C "
          "power-of-two check fails after group normalization."),
    Chunk("cli", ("should_use_color", "exit_with_usage", "exit_with_error", "exit_with_col_error",
                  "getc_or_die", "fclose_or_die", "base_name", "main"), "pub fn run() -> i32",
          "Implement Linux arguments, open/seek behavior, diagnostics, and dispatch to the supplied "
          "Rust modules. Use owned OsString arguments and raw Unix filename bytes. Map Error::Input "
          "to exit status 2, Output to 3, BackwardSeek to 5, and InvalidGroup to 1, with the C "
          "messages. Match perror text without Rust's '(os error N)' suffix. Check mode-specific "
          "column bounds where C checks them, including its upper limit of 256 for normal, bits "
          "and little-endian modes. Reject reverse C include and little-endian with status 255. "
          "For reverse input, rewind a seekable file after the initial seek and account for bytes "
          "the C reader consumes before a failed rewind on a pipe. Flush stdout and output "
          "files before returning. The supplied crate entry point exits with the returned status."),
)


def function_source(c_source, name):
    start = re.search(rf"(?m)^(?:static [^\n]*?\b|int ){name}\(", c_source)
    if start is not None:
        body = c_source[start.start():]
        end = re.search(r"(?m)^}$", body)
        if end is not None:
            return body[:end.end()]
    raise TranslationError(f"missing complete TinyXXD C function {name}")


def source_context(chunk, c_source, types):
    config = c_source[c_source.index("enum { COLS"):c_source.index("// This is an EBCDIC")]
    functions = [function_source(c_source, name) for name in chunk.functions]
    if chunk.name == "cli":
        functions.insert(1, next(line for line in c_source.splitlines()
                                 if line.startswith("static const char* USAGE =")))
        interface = "\n".join(f"- `crate::{other.name}::{other.interface.removeprefix('pub fn ')}`"
                              for other in CHUNKS if other != chunk)
        dependencies = "\n# Implemented modules available to the CLI\n" + interface
    else:
        dependencies = ""
    scope = "\n\n".join([config.strip(), *functions])
    return (
        f"# TinyXXD chunk `{chunk.name}`\n\n"
        f"Implement `{chunk.interface}` in `{chunk.name}.rs`.\n\n{chunk.notes}\n"
        f"{dependencies}\n# Supplied shared Rust types in `crate::types`\n```rust\n{types}```\n\n"
        "The crate also provides `crate::data` with 256-entry arrays `ETOA64` (`u8`), "
        "`HEX_DIGIT_TABLE` (`i8`, invalid digits are -1), `EBCDIC_COLOR_TABLE` (`u8`), "
        "and `ASCII_COLOR_TABLE` (`u8`).\n\n"
        f"# Pinned TinyXXD C functions for this chunk\n```c\n{scope}\n```"
    )


def formatter(module, **options):
    fields = "".join(f"{key}: {str(value).lower()}, " for key, value in options.items())
    return f"{module}::render(&mut input, &mut output, &Format {{ {fields}..Format::default() }})"


def include(*, cols=12, name="None", bits=False, capitalize=False, terminate_nul=False, uppercase=False):
    options = f"Format {{ cols: {cols}, uppercase: {str(uppercase).lower()}, ..Format::default() }}"
    flags = ", ".join(str(value).lower() for value in (bits, capitalize, terminate_nul))
    return f"include::render(&mut input, &mut output, &{options}, {name}, {flags})"


def reverse(mode, *, cols=16, base=0, patch=False):
    if patch:
        destination = 'Destination::File(&mut OpenOptions::new().write(true).open("out.bin").unwrap())'
    else:
        destination = "Destination::Stream(&mut output)"
    return f"reverse::decode(&mut input, &mut {destination}, Reverse::{mode}, {cols}, {base})"


# The C CLI interprets the real flags. The test harness invokes the Rust
# module using independently specified values after argument parsing.
PROBES = {
    "plain": {
        "plain hexadecimal": formatter("plain", cols=30),
        "plain custom columns": formatter("plain", cols=8),
        "plain without wrapping": formatter("plain", cols=0, uppercase=True),
        "empty unwrapped plain": formatter("plain", cols=0),
        "exact plain row": formatter("plain", cols=4),
    },
    "reverse": {
        "plain reverse bytes": reverse("Plain", cols=30),
        "plain reverse whitespace": reverse("Plain", cols=30),
        "normal reverse positions": reverse("Normal"),
        "reverse patch preserves tail": reverse("Normal", patch=True),
        "reverse seek addend": reverse("Normal", base=3, patch=True),
        "bit reverse rows": reverse("Bits", cols=2),
        "reverse out-of-order file patch": reverse("Normal", cols=2, patch=True),
    },
    "include": {
        "C include stdin": include(),
        "named C include and NUL": include(name='Some(b"sample_bin")', capitalize=True, terminate_nul=True),
        "C include binary": include(cols=6, name='Some(b"sample_bin")', bits=True),
        "empty named C include": include(name='Some(b"9-a")', terminate_nul=True),
        "C include uppercase hex": include(cols=3, name='Some(b"out")', uppercase=True),
    },
    "normal": {
        "empty default dump": formatter("normal"),
        "all byte values": formatter("normal"),
        "default partial row": formatter("normal"),
        "hex groups and narrow rows": formatter("normal", cols=5, group=1),
        "ungrouped hexadecimal": formatter("normal", group=16),
        "uppercase hex": formatter("normal", uppercase=True),
        "decimal offsets": formatter("normal", offset=17, decimal=True),
        "hex addend": formatter("normal", offset=256),
        "autoskip internal zero rows": formatter("normal", cols=8, autoskip=True),
        "autoskip trailing zero rows": formatter("normal", cols=8, autoskip=True),
        "EBCDIC rendering": formatter("normal", ascii=False),
        "forced color": formatter("normal", color=True),
        "input length": formatter("normal", length=7),
    },
    "bits": {
        "binary digits": formatter("bits", cols=6, group=1),
        "forced bits color": formatter("bits", cols=6, group=1, color=True),
        "EBCDIC binary digits": formatter("bits", cols=6, group=1, ascii=False),
        "bits ASCII finite length": formatter("bits", cols=6, group=1, length=4),
    },
    "little_endian": {
        "little endian short group": formatter("little_endian", cols=7, group=4),
        "little endian full rows": formatter("little_endian", group=4),
        "little endian decimal uppercase": formatter("little_endian", cols=8, group=2, decimal=True, uppercase=True),
        "little endian forced color": formatter("little_endian", group=4, color=True),
    },
}


def probe_source(name):
    arms = "\n".join(f"        {json.dumps(case)} => {call}," for case, call in PROBES[name].items())
    return f"""mod types;
mod data;
mod {name};

use std::fs::OpenOptions;
use std::io::{{self, Write}};
use types::{{Destination, Format, Reverse}};

fn main() {{
    let mut input = io::stdin().lock();
    let mut output = io::stdout().lock();
    match std::env::args().nth(1).unwrap().as_str() {{
{arms}
        _ => unreachable!(),
    }}.unwrap();
    output.flush().unwrap();
}}
"""
