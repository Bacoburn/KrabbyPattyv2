/* Check how much a bounded sink accepted.
 * Mode 0 is the defined demo path. Mode 1 illustrates the bug described in contract.md. */

#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

static size_t write_chunk(size_t requested, size_t capacity)
{
    return requested < capacity ? requested : capacity;
}

static int32_t compute(int value, int mode)
{
    size_t requested = (size_t)abs(value) + 1;
    size_t capacity = mode == 0 ? requested : requested - 1;
    write_chunk(requested, capacity);
    return (int32_t)requested;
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

    printf("%" PRId32 "\n", compute(value, mode));
    return 0;
}
