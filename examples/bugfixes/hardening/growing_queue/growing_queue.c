/* Reads up to 32 integers into a growing queue and prints them in order.
 * A failed read releases the queue. Reallocation keeps the old pointer on failure. */

#include <stdio.h>
#include <stdlib.h>

static int grow(int **items, size_t *capacity)
{
    size_t next_capacity = *capacity == 0 ? 2 : *capacity * 2;
    int *next = realloc(*items, next_capacity * sizeof *next);
    if (next == NULL)
        return 0;
    *items = next;
    *capacity = next_capacity;
    return 1;
}

int main(void)
{
    int requested;
    if (scanf("%3d", &requested) != 1 || requested < 0 || requested > 32) {
        puts("invalid");
        return 0;
    }

    int *items = NULL;
    size_t length = 0;
    size_t capacity = 0;
    while (length < (size_t)requested) {
        int value;
        if (scanf("%8d", &value) != 1) {
            free(items);
            puts("invalid");
            return 0;
        }
        if (length == capacity && !grow(&items, &capacity)) {
            free(items);
            fputs("allocation failed\n", stderr);
            return 1;
        }
        items[length++] = value;
    }
    for (size_t i = 0; i < length; i++)
        printf("%s%d", i == 0 ? "" : " ", items[i]);
    putchar('\n');
    free(items);
    return 0;
}
