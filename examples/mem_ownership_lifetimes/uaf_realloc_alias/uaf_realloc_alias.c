/* Preserve a cursor across reallocation.
 * C mode 0 is the defined demo path. Mode 1 intentionally contains undefined behavior. */

#include <stdio.h>
#include <stdlib.h>

static void *allocate(size_t size)
{
    void *memory = malloc(size);
    if (memory == NULL) {
        fputs("allocation failed\n", stderr);
        exit(EXIT_FAILURE);
    }
    return memory;
}

static int compute(int value, int mode)
{
    int *items = allocate(2 * sizeof *items);
    items[0] = value;
    items[1] = value + 7;
    const int *cursor = &items[1];
    if (mode == 1) {
        int *grown = realloc(items, 4 * sizeof *items);
        if (grown == NULL) {
            free(items);
            fputs("allocation failed\n", stderr);
            exit(EXIT_FAILURE);
        }
        items = grown;
    }
    int result = *cursor;
    free(items);
    return result;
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
