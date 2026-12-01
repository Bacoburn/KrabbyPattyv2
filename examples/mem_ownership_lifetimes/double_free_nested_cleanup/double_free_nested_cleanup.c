/* Release a child owned by a container.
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

struct container {
    int *child;
};

static void destroy(struct container *box)
{
    free(box->child);
    free(box);
}

static int compute(int value, int mode)
{
    struct container *box = allocate(sizeof *box);
    box->child = allocate(sizeof *box->child);
    *box->child = 4 * value;
    int result = *box->child;
    int *child = box->child;
    destroy(box);
    if (mode == 1) {
        free(child);
    }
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
