/* Check a sentinel before using an offset.
 * Mode 0 is the defined demo path. Mode 1 illustrates the bug described in contract.md. */

#include <string.h>
#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

static int find_colon(const char *record)
{
    const char *colon = strchr(record, ':');
    return colon == NULL ? -1 : (int)(colon - record);
}

static int32_t compute(int value, int mode)
{
    char record[] = {'a', (char)('0' + abs(value) % 10), mode == 0 ? ':' : '-', 'b', '\0'};
    return find_colon(record) + 1;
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
