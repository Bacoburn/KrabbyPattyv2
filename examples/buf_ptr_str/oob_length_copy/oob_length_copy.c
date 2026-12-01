/* Copy more than the destination can hold.
 * C mode 0 is the defined demo path. Mode 1 intentionally contains undefined behavior. */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static int compute(int value, int mode)
{
    const int source[5] = {value, value + 1, value + 2, value + 3, value + 4};
    int destination[4] = {0};
    size_t length = mode == 0 ? 3 : 5;
    memcpy(destination, source, length * sizeof destination[0]); /* Overrun in mode 1. */
    return destination[0] + destination[1] + destination[2];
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

    printf("%d\n", compute(value, mode));
    return 0;
}
