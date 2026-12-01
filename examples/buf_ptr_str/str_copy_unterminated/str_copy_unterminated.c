/* Copy three bytes as a C string.
 * C mode 0 is the defined demo path. Mode 1 intentionally contains undefined behavior. */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static int compute(int value, int mode)
{
    char digits[3] = {(char)('0' + abs(value) % 10), '4', '2'};
    char terminated[4] = {digits[0], digits[1], digits[2], '\0'};
    char copy[4];
    strcpy(copy, mode == 0 ? terminated : digits); /* Bug: digits has no NUL in mode 1. */
    return copy[0] - '0';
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
