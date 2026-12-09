1. Select the EBDA when its segment is nonzero. Otherwise select the last KiB of base memory when its size is nonzero.
2. Probe that single primary region for 1024 bytes and keep any match.
3. If there is no primary match, search the 64 KiB ROM region beginning at 0xF0000.
