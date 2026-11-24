/* Reads a six-byte binary header from stdin and prints a big-endian 16-bit
 * category followed by a little-endian 32-bit sequence number. */

#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>

int main(void)
{
    unsigned char header[6];
    if (fread(header, 1, sizeof header, stdin) != sizeof header) {
        if (ferror(stdin)) {
            fputs("read failed\n", stderr);
            return 1;
        }
        puts("invalid");
        return 0;
    }

    unsigned category = ((unsigned)header[0] << 8) | header[1];
    uint32_t sequence = (uint32_t)header[2] | ((uint32_t)header[3] << 8) |
                        ((uint32_t)header[4] << 16) | ((uint32_t)header[5] << 24);
    printf("%u %" PRIu32 "\n", category, sequence);
    return 0;
}
