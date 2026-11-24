/* Reads a count from 0 to 32. Three workers claim array indices with an
 * atomic counter, fill in their squares, and print the results in order. */

#include <pthread.h>
#include <stdatomic.h>
#include <stdio.h>

struct work {
    atomic_size_t next;
    size_t count;
    size_t squares[32];
};

static void *fill_squares(void *context)
{
    struct work *work = context;
    for (;;) {
        size_t index = atomic_fetch_add_explicit(&work->next, 1, memory_order_relaxed);
        if (index >= work->count)
            return NULL;
        /* The counter gives each worker exclusive access to its claimed slot. */
        work->squares[index] = index * index;
    }
}

int main(void)
{
    int count;
    if (scanf("%3d", &count) != 1 || count < 0 || count > 32) {
        puts("invalid");
        return 0;
    }

    struct work work = {.count = (size_t)count};
    atomic_init(&work.next, 0);
    pthread_t threads[3];
    size_t started = 0;
    while (started < 3 &&
           pthread_create(&threads[started], NULL, fill_squares, &work) == 0)
        started++;
    for (size_t i = 0; i < started; i++) {
        if (pthread_join(threads[i], NULL) != 0) {
            fputs("worker failed\n", stderr);
            return 1;
        }
    }
    if (started != 3) {
        fputs("worker failed\n", stderr);
        return 1;
    }

    for (size_t i = 0; i < work.count; i++)
        printf("%s%zu", i == 0 ? "" : " ", work.squares[i]);
    putchar('\n');
    return 0;
}
