/* Free both ends of a list even when they refer to the same singleton node.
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

struct node {
    int value;
    struct node *next;
};

static int compute(int value, int mode)
{
    struct node *first = allocate(sizeof *first);
    *first = (struct node){.value = value, .next = NULL};

    struct node *last = first;
    if (mode == 0) {
        last = allocate(sizeof *last);
        *last = (struct node){.value = value + 1, .next = NULL};
        first->next = last;
    }

    int result = first->value;
    if (first->next != NULL) {
        result += last->value;
    }

    free(first);
    free(last); /* Bug: a singleton has one allocation for both ends. */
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
