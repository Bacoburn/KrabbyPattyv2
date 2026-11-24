/* Counts Unicode scalar values in UTF-8 input through EOF. Rejects
 * malformed, truncated, overlong, and surrogate encodings. */

#include <stdint.h>
#include <stdio.h>

static int read_scalar(int lead)
{
    unsigned remaining;
    uint32_t scalar, minimum;
    if (lead <= 0x7f)
        return 1;
    if (lead >= 0xc2 && lead <= 0xdf) {
        remaining = 1;
        scalar = (uint32_t)lead & 0x1f;
        minimum = 0x80;
    } else if (lead >= 0xe0 && lead <= 0xef) {
        remaining = 2;
        scalar = (uint32_t)lead & 0x0f;
        minimum = 0x800;
    } else if (lead >= 0xf0 && lead <= 0xf4) {
        remaining = 3;
        scalar = (uint32_t)lead & 0x07;
        minimum = 0x10000;
    } else {
        return 0;
    }

    for (unsigned i = 0; i < remaining; i++) {
        int byte = getchar();
        if (byte < 0x80 || byte > 0xbf)
            return 0;
        scalar = (scalar << 6) | ((uint32_t)byte & 0x3f);
    }
    return scalar >= minimum && scalar <= 0x10ffff &&
           !(scalar >= 0xd800 && scalar <= 0xdfff);
}

int main(void)
{
    size_t count = 0;
    int lead;
    while ((lead = getchar()) != EOF) {
        if (!read_scalar(lead)) {
            if (ferror(stdin)) {
                fputs("read failed\n", stderr);
                return 1;
            }
            puts("invalid");
            return 0;
        }
        if (count == SIZE_MAX) {
            fputs("count overflow\n", stderr);
            return 1;
        }
        count++;
    }
    if (ferror(stdin)) {
        fputs("read failed\n", stderr);
        return 1;
    }
    printf("%zu\n", count);
    return 0;
}
