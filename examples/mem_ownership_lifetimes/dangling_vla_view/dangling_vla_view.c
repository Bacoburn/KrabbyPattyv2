/* Borrow a variable-length array beyond its block.
 * C mode 0 is the defined demo path. Mode 1 intentionally contains undefined behavior. */

#include <stdio.h>
#include <stdlib.h>

static int compute(int value, int mode)
{
    int saved = 0;
    const int *last = &saved;
    size_t length = 1 + (size_t)(abs(value) % 4);
    {
        int work[length];
        work[length - 1] = value - (int)length;
        if (mode == 1) {
            last = &work[length - 1];
        } else {
            saved = work[length - 1];
        }
    }
    return *last;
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
