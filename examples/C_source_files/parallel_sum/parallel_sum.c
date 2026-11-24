/* Reads a count and up to 64 integers. Two workers sum disjoint halves,
 * then main joins them and prints the combined total. */

#include <inttypes.h>
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>

struct task {
    const int *values;
    size_t count;
    int64_t total;
};

static void *sum_chunk(void *context)
{
    struct task *task = context;
    for (size_t i = 0; i < task->count; i++)
        task->total += task->values[i];
    return NULL;
}

int main(void)
{
    int values[64];
    int count;
    if (scanf("%3d", &count) != 1 || count < 0 || count > 64) {
        puts("invalid");
        return 0;
    }
    for (int i = 0; i < count; i++) {
        if (scanf("%9d", &values[i]) != 1) {
            puts("invalid");
            return 0;
        }
    }

    size_t middle = (size_t)count / 2;
    struct task tasks[] = {
        {.values = values, .count = middle},
        {.values = values + middle, .count = (size_t)count - middle},
    };
    pthread_t threads[2];
    size_t started = 0;
    while (started < 2 &&
           pthread_create(&threads[started], NULL, sum_chunk, &tasks[started]) == 0)
        started++;

    for (size_t i = 0; i < started; i++) {
        if (pthread_join(threads[i], NULL) != 0) {
            fputs("worker failed\n", stderr);
            return 1;
        }
    }
    if (started != 2) {
        fputs("worker failed\n", stderr);
        return 1;
    }

    printf("%" PRId64 "\n", tasks[0].total + tasks[1].total);
    return 0;
}
