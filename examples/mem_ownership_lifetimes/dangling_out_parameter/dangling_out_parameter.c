/* Store a borrowed local array in an output descriptor that the caller keeps.
 * C mode 0 is the defined demo path. Mode 1 intentionally contains undefined behavior. */

#include <stdio.h>
#include <stdlib.h>

struct view {
    const int *items;
    size_t length;
};

static void make_view(struct view *out, int value)
{
    int scratch[2] = {value, value + 1};
    *out = (struct view){.items = scratch, .length = 2};
    /* Bug: out keeps a pointer after scratch goes out of scope. */
}

static int compute(int value, int mode)
{
    int stable[2] = {value, value + 1};
    struct view view = {.items = stable, .length = 2};
    if (mode == 1) {
        make_view(&view, value);
    }

    int total = 0;
    for (size_t i = 0; i < view.length; ++i) {
        total += view.items[i];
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
