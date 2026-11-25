"""Deterministic OpenTTD save-container fixtures."""

import struct


def container(tag=b"OTTN", version=1, blob=b""):
    return tag + struct.pack(">H", version) + b"\x00\x00" + blob


def gamma(value):
    if value <= 0x7F:
        return bytes([value])
    if value <= 0x3FFF:
        return bytes([0x80 | (value >> 8), value & 0xFF])
    return bytes([0xC0 | (value >> 16), (value >> 8) & 0xFF, value & 0xFF])


def riff_chunk(tag, payload):
    length = len(payload)
    return (tag + bytes([0x00, (length >> 16) & 0xFF, (length >> 8) & 0xFF,
                         length & 0xFF]) + payload)


def table_chunk(tag, fields, record_sizes):
    header = bytearray()
    for key, field_type in fields:
        header.append(field_type)
        header += gamma(len(key))
        header += key
    header.append(0)
    body = gamma(len(header) + 1) + bytes(header)
    for size in record_sizes:
        body += gamma(size + 1) + bytes(size)
    body += gamma(0)
    return tag + bytes([0x03]) + body


TERMINATOR = bytes(4)


def build_fixtures():
    """Return (name, bytes, expected_verdict) triples."""
    fixtures = []

    fixtures.append(("valid_empty", container(blob=TERMINATOR),
                     "true_equivalence"))

    blob = riff_chunk(b"MAP ", b"\xde\xad\xbe\xef") + TERMINATOR
    fixtures.append(("valid_riff", container(blob=blob), "true_equivalence"))

    blob = table_chunk(b"PLYR", [(b"foo", 0x02)], [3]) + TERMINATOR
    fixtures.append(("valid_table", container(blob=blob), "true_equivalence"))

    fixtures.append(("bad_tag", container(tag=b"NOPE", blob=TERMINATOR),
                     "true_equivalence"))
    fixtures.append(("compressed_out_of_scope", container(tag=b"OTTZ", blob=b""),
                     "true_equivalence"))
    fixtures.append(("truncated_header", b"OTT", "true_equivalence"))

    blob = b"MAP " + bytes([0x00, 0x00, 0x64]) + b"\x00" * 4
    fixtures.append(("riff_length_out_of_bounds", container(blob=blob),
                     "security_win"))

    bad_header = b"PLYR" + bytes([0x03]) + gamma(8) + bytes([0x02]) + gamma(60) + b"ab"
    fixtures.append(("table_key_overread", container(blob=bad_header),
                     "security_win"))

    fixtures.append(("missing_terminator", container(blob=b"MAP " + bytes([0])),
                     "security_win"))

    return fixtures


if __name__ == "__main__":
    for name, payload, expected in build_fixtures():
        print(f"{name}\t{len(payload)} bytes\t{expected}")
