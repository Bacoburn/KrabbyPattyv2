/* Check the range status of a numeric parse.
 * Mode 0 is the defined demo path. Mode 1 illustrates the bug described in contract.md. */

#include <errno.h>
#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

static long compute(int value, int mode)
{
    char text[12];
    snprintf(text, sizeof text, "%d", value);
    errno = 0;
    const char *field = mode == 0 ? text : "99999999999999999999999999999999999999999999";
    return strtol(field, NULL, 10);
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

    printf("%ld" "\n", compute(value, mode));
    return 0;
}
