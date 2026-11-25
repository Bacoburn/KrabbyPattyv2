"""Deterministic OpenTTD save-container fixtures.

Dev fixtures are visible to the reconstruction model. Hidden fixtures are
scored only after the candidate is frozen; using them for repair turns them
into dev data and requires a fresh held-out set.
"""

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


def build_fixtures(suite=None):
    """Return (name, bytes, expected_verdict, suite) tuples.

    The optional suite value is "dev" or "hidden". With no value, both suites
    are returned for inventory and regression purposes.
    """
    fixtures = []

    fixtures.append(("valid_empty", container(blob=TERMINATOR),
                     "true_equivalence", "dev"))

    blob = riff_chunk(b"MAP ", b"\xde\xad\xbe\xef") + TERMINATOR
    fixtures.append(("valid_riff", container(blob=blob), "true_equivalence", "dev"))

    blob = table_chunk(b"PLYR", [(b"foo", 0x02)], [3]) + TERMINATOR
    fixtures.append(("valid_table", container(blob=blob), "true_equivalence", "dev"))

    fixtures.append(("bad_tag", container(tag=b"NOPE", blob=TERMINATOR),
                     "true_equivalence", "dev"))
    fixtures.append(("compressed_out_of_scope", container(tag=b"OTTZ", blob=b""),
                     "true_equivalence", "dev"))
    fixtures.append(("truncated_header", b"OTT", "true_equivalence", "dev"))

    blob = b"MAP " + bytes([0x00, 0x00, 0x64]) + b"\x00" * 4
    fixtures.append(("riff_length_out_of_bounds", container(blob=blob),
                     "security_win", "dev"))

    bad_header = b"PLYR" + bytes([0x03]) + gamma(8) + bytes([0x02]) + gamma(60) + b"ab"
    fixtures.append(("table_key_overread", container(blob=bad_header),
                     "security_win", "dev"))

    fixtures.append(("missing_terminator", container(blob=b"MAP " + bytes([0])),
                     "security_win", "dev"))

    blob = (riff_chunk(b"MAP ", b"\x01\x02")
            + table_chunk(b"PLYR", [(b"owner", 0x04)], [2]) + TERMINATOR)
    fixtures.append(("hidden_multi_chunk", container(blob=blob),
                     "true_equivalence", "hidden"))

    blob = b"ABCD" + bytes([0x01]) + TERMINATOR
    fixtures.append(("hidden_unsupported_chunk", container(blob=blob),
                     "true_equivalence", "hidden"))

    blob = table_chunk(b"PLYR", [(b"k" * 200, 0x02)], [1]) + TERMINATOR
    fixtures.append(("hidden_multibyte_gamma", container(blob=blob),
                     "true_equivalence", "hidden"))

    blob = b"DATA" + bytes([0x00, 0x01, 0x00, 0x00])
    fixtures.append(("hidden_riff_out_of_bounds", container(blob=blob),
                     "security_win", "hidden"))

    bad_header = (b"PLYR" + bytes([0x03]) + gamma(8) + bytes([0x02])
                  + gamma(5000) + b"xy")
    fixtures.append(("hidden_gamma_overread", container(blob=bad_header),
                     "security_win", "hidden"))

    if suite is None:
        return fixtures
    if suite not in ("dev", "hidden"):
        raise ValueError("suite must be dev or hidden")
    return [fixture for fixture in fixtures if fixture[3] == suite]


if __name__ == "__main__":
    for name, payload, expected, suite in build_fixtures():
        print(f"{name}\t{suite}\t{len(payload)} bytes\t{expected}")
