/* Two workers increment a shared atomic counter input times each.
 * Reads a count from 0 to 8 and prints the results after joining workers. */

#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#include <stdatomic.h>

enum { WORKERS = 2 };

struct state {
    int n;
    atomic_int total;
};

struct job {
    struct state *state;
    int id;
};

static void *worker(void *argument)
{
    struct job *job = argument;
    struct state *state = job->state;
    for (int i = 0; i < state->n; ++i)
        atomic_fetch_add_explicit(&state->total, 1, memory_order_relaxed);
    return NULL;
}

static void worker_failed(void)
{
    fputs("worker failed\n", stderr);
    exit(EXIT_FAILURE);
}

int main(void)
{
    int n;
    if (scanf("%2d", &n) != 1 || n < 0 || n > 8) {
        puts("invalid");
        return 0;
    }

    struct state state = {.n = n};
    atomic_init(&state.total, 0);
    pthread_t threads[WORKERS];
    struct job jobs[WORKERS];
    for (int i = 0; i < WORKERS; ++i) {
        jobs[i] = (struct job){.state = &state, .id = i};
        if (pthread_create(&threads[i], NULL, worker, &jobs[i]) != 0)
            worker_failed();
    }
    for (int i = 0; i < WORKERS; ++i) {
        if (pthread_join(threads[i], NULL) != 0)
            worker_failed();
    }

    printf("%d\n", atomic_load(&state.total));
    return 0;
}
