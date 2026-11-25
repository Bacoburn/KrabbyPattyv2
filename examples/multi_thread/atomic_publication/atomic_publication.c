/* One worker publishes a payload with release ordering and a reader checks the acquire observation.
 * Reads a count from 0 to 8 and prints the results after joining workers. */

#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#include <stdatomic.h>

enum { WORKERS = 2 };

struct state {
    int n;
    atomic_int payload;
    atomic_int ready;
};

struct job {
    struct state *state;
    int id;
    int valid;
};

static void *worker(void *argument)
{
    struct job *job = argument;
    struct state *state = job->state;
    int expected = 50 + state->n;
    if (job->id == 0) {
        atomic_store_explicit(&state->payload, expected, memory_order_relaxed);
        atomic_store_explicit(&state->ready, 1, memory_order_release);
    } else {
        int ready = atomic_load_explicit(&state->ready, memory_order_acquire);
        job->valid = !ready ||
            atomic_load_explicit(&state->payload, memory_order_relaxed) == expected;
    }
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
    atomic_init(&state.payload, -1);
    atomic_init(&state.ready, 0);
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

    printf("%d %d\n", atomic_load(&state.payload), jobs[1].valid);
    return 0;
}
