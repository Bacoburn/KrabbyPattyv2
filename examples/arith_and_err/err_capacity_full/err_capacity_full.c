/* Propagate a failed append.
 * Mode 0 is the defined demo path. Mode 1 illustrates the bug described in contract.md. */

#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

struct queue {
    int items[2];
    size_t len;
};

static int push(struct queue *queue, int item)
{
    if (queue->len == 2) {
        return -1;
    }
    queue->items[queue->len++] = item;
    return 0;
}

static int32_t compute(int value, int mode)
{
    struct queue queue = {.items = {value, value + 1}, .len = mode == 0 ? 1 : 2};
    push(&queue, value + 2);
    return queue.items[queue.len - 1];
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

    printf("%" PRId32 "\n", compute(value, mode));
    return 0;
}
