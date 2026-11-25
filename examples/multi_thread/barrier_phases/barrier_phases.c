#define _POSIX_C_SOURCE 200809L

/* Two workers contribute values, rendezvous, and then each observes the combined total.
 * Reads a count from 0 to 8 and prints the results after joining workers. */

#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#include <stdatomic.h>

enum { WORKERS = 2 };

struct state {
    int n;
    pthread_barrier_t barrier;
    atomic_int total;
};

struct job {
    struct state *state;
    int id;
    int seen;
};

static void *worker(void *argument)
{
    struct job *job = argument;
    struct state *state = job->state;
    atomic_fetch_add_explicit(&state->total, state->n + job->id, memory_order_relaxed);
    pthread_barrier_wait(&state->barrier);
    job->seen = atomic_load_explicit(&state->total, memory_order_relaxed);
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
    if (pthread_barrier_init(&state.barrier, NULL, WORKERS) != 0)
        worker_failed();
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

    printf("%d %d\n", jobs[0].seen, jobs[1].seen);
    pthread_barrier_destroy(&state.barrier);
    return 0;
}
