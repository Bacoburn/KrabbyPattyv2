/* Return a field pointer into a struct parameter passed by value.
 * C mode 0 is the defined demo path. Mode 1 intentionally contains undefined behavior. */

#include <stdio.h>
#include <stdlib.h>

struct packet {
    int raw;
    int adjusted;
};

static const int *adjusted_field(struct packet copy)
{
    return &copy.adjusted; /* Bug: copy is a by-value parameter. */
}

static int compute(int value, int mode)
{
    struct packet packet = {.raw = value, .adjusted = value + 2};
    if (mode == 1) {
        return *adjusted_field(packet);
    }
    return packet.adjusted;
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
