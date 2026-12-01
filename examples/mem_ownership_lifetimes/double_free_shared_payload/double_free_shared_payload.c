/* Let two consumers each free a shared payload.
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

struct payload {
    int reading;
};

static int read_and_release(struct payload *payload, int release)
{
    int reading = payload->reading;
    if (release) {
        free(payload);
    }
    return reading;
}

static int compute(int value, int mode)
{
    struct payload *payload = allocate(sizeof *payload);
    payload->reading = value;
    struct payload *shared = payload;
    int left = payload->reading;
    int right = read_and_release(shared, 1);

    if (mode == 1) {
        free(payload); /* Bug: the other consumer already released the payload. */
    }
    return left + right;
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
