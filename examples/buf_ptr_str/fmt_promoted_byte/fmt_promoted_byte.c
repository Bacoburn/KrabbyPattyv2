/* Pass a promoted byte to a floating-point specifier.
 * C mode 0 is the defined demo path. Mode 1 intentionally contains undefined behavior. */

#include <stdio.h>
#include <stdlib.h>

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

    unsigned char letter = (unsigned char)('A' + abs(value) % 26);
    if (mode == 1) {
        printf("%f\n", letter); /* Bug: the promoted argument is int. */
    } else {
        printf("%c\n", letter);
    }
    return 0;
}
