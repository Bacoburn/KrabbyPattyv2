"""Deterministic PAK fixtures for the bipartite differential harness."""

import struct


def header(directory_offset, directory_length, signature=b"PACK"):
    return signature + struct.pack("<II", directory_offset, directory_length)


def entry(name, position, length):
    if len(name) > 56:
        raise ValueError("name exceeds the 56-byte PAK field")
    raw = name + b"\x00" * (56 - len(name))
    return entry_raw(raw, position, length)


def entry_raw(name_field, position, length):
    if len(name_field) != 56:
        raise ValueError("name field must be exactly 56 bytes")
    return name_field + struct.pack("<II", position, length)


def build_fixtures():
    """Return (name, bytes, expected_verdict) triples."""
    fixtures = []

    fixtures.append(("valid_empty", header(12, 0), "true_equivalence"))

    data = b"ABCD"
    directory = entry(b"gamma.txt", 12, 2) + entry(b"maps/e1m1.bsp", 14, 2)
    fixtures.append(("valid_two", header(16, 128) + data + directory,
                     "true_equivalence"))

    directory = entry(b"progs.dat", 76, 4)
    fixtures.append(("valid_mid_directory", header(12, 64) + directory + b"DATA",
                     "true_equivalence"))

    fixtures.append(("bad_signature", header(12, 0, signature=b"NOPE"),
                     "true_equivalence"))
    fixtures.append(("truncated_header", b"PAC", "true_equivalence"))

    fixtures.append(("dirlen_not_multiple", header(12, 65) + bytes(65),
                     "security_win"))
    fixtures.append(("directory_out_of_bounds", header(0xFFFFFFF0, 64) + bytes(64),
                     "security_win"))

    non_terminated = entry_raw(b"A" * 56, 0x01010101, 0x01010101)
    fixtures.append(("name_without_nul", header(12, 64) + non_terminated,
                     "security_win"))

    fixtures.append(("entry_out_of_bounds",
                     header(12, 64) + entry(b"big.bin", 999, 100),
                     "latent_hardened"))

    oversized = 64 * 2049
    fixtures.append(("too_many_entries", header(12, oversized) + bytes(oversized),
                     "latent_hardened"))

    return fixtures


if __name__ == "__main__":
    for name, payload, expected in build_fixtures():
        print(f"{name}\t{len(payload)} bytes\t{expected}")
