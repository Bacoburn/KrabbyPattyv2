/* Preserve an oversized quotient in a wider type.
 * Mode 0 is the defined demo path. Mode 1 illustrates the bug described in contract.md. */

#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

static int64_t compute(int value, int mode)
{
    int32_t numerator = mode == 0 ? value : INT32_MIN;
    int32_t denominator = mode == 0 ? 2 : -1;
    return numerator / denominator; /* The division occurs in 32 bits. */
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

    printf("%" PRId64 "\n", compute(value, mode));
    return 0;
}
