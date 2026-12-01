/* Keep a cursor into the previous allocation after replacing a buffer.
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
    int *buffer = allocate(2 * sizeof *buffer);
    buffer[0] = value;
    buffer[1] = value + 4;
    const int *cursor = &buffer[1];

    if (mode == 1) {
        int *replacement = allocate(3 * sizeof *replacement);
        replacement[0] = buffer[0];
        replacement[1] = buffer[1];
        replacement[2] = 0;
        free(buffer);
        buffer = replacement;
        /* Bug: cursor still points into the previous allocation. */
    }

    int result = *cursor;
    free(buffer);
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
