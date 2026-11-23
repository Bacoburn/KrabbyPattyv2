/* Runs two workers that increment one shared counter under a mutex.
 * Print the deterministic total after both workers finish. */

#include <pthread.h>
#include <stdio.h>

struct counter {
    pthread_mutex_t lock;
    int repetitions;
    int total;
};

static void *increment(void *context)
{
    struct counter *counter = context;
    for (int i = 0; i < counter->repetitions; i++) {
        pthread_mutex_lock(&counter->lock);
        counter->total += 1;
        pthread_mutex_unlock(&counter->lock);
    }
    return NULL;
}

int main(void)
{
    struct counter counter = {.lock = PTHREAD_MUTEX_INITIALIZER};
    if (scanf("%5d", &counter.repetitions) != 1 ||
        counter.repetitions < 0 || counter.repetitions > 1000) {
        pthread_mutex_destroy(&counter.lock);
        puts("invalid");
        return 0;
    }

    pthread_t workers[2];
    size_t started = 0;
    while (started < 2 &&
           pthread_create(&workers[started], NULL, increment, &counter) == 0)
        started++;
    for (size_t i = 0; i < started; i++) {
        if (pthread_join(workers[i], NULL) != 0) {
            fputs("worker failed\n", stderr);
            return 1;
        }
    }
    pthread_mutex_destroy(&counter.lock);
    if (started != 2) {
        fputs("worker failed\n", stderr);
        return 1;
    }

    printf("%d\n", counter.total);
    return 0;
}
