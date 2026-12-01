/* Ignore a helper's failure status and read its unwritten output argument.
 * C mode 0 is the defined demo path. Mode 1 intentionally contains undefined behavior. */

#include <stdio.h>
#include <stdlib.h>

static int lookup(int value, int mode, int *out)
{
    if (mode == 1) {
        return 0;
    }
    *out = 2 * value;
    return 1;
}

static int compute(int value, int mode)
{
    int result;
    (void)lookup(value, mode, &result);
    return result; /* Bug in mode 1: a failed lookup leaves result unwritten. */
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
