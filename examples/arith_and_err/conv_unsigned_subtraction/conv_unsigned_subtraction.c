/* Keep the sign of a spending deficit.
 * Mode 0 is the defined demo path. Mode 1 illustrates the bug described in contract.md. */

#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

static uint32_t compute(int value, int mode)
{
    uint32_t available = (uint32_t)abs(value) + (mode == 0 ? 5 : 0);
    uint32_t cost = mode == 0 ? 5 : available + 5;
    return available - cost;
}

static int parse_arg(const char *text, int minimum, int maximum, int *out)
{
    if (*text != '+' && *text != '-' && (*text < '0' || *text > '9')) {
        return 0;
    }

    char *end;
    long value = strtol(text, &end, 10);
    if (end == text || *end != '\0' || value < minimum || value > maximum) {
        return 0;
    }
    *out = (int)value;
    return 1;
}

int main(int argc, char **argv)
{
    int value, mode;
    if (argc != 3 || !parse_arg(argv[1], -99, 99, &value)
        || !parse_arg(argv[2], 0, 1, &mode)) {
        puts("invalid");
        return 0;
    }

    printf("%" PRIu32 "\n", compute(value, mode));
    return 0;
}
