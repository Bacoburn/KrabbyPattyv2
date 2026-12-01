/* Trust a payload length without a payload.
 * C mode 0 is the defined demo path. Mode 1 intentionally contains undefined behavior. */

#include <stdio.h>
#include <stdlib.h>

struct packet {
    const int *data;
    size_t length;
};

static int compute(int value, int mode)
{
    const int payload[2] = {value, value + 1};
    struct packet packet = {
        .data = mode == 0 ? payload : NULL,
        .length = 2,
    };
    int total = 0;
    for (size_t index = 0; index < packet.length; ++index) {
        total += packet.data[index];
    }
    return total;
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
