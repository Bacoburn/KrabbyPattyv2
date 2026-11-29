#define _POSIX_C_SOURCE 200809L

/* Two workers contribute values, rendezvous, and then each observes the combined total.
 * Reads a count from 0 to 8 and prints the results after joining workers.
 * The one-shot barrier uses a mutex and condition variable so the example
 * builds on hosts that do not provide pthread_barrier_t. */

#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#include <stdatomic.h>

enum { WORKERS = 2 };

struct state {
    int n;
    pthread_mutex_t mutex;
    pthread_cond_t condition;
    int arrivals;
    int released;
    atomic_int total;
};

struct job {
    struct state *state;
    int id;
    int seen;
};

static void worker_failed(void);

static int barrier_wait(struct state *state)
{
    int result = pthread_mutex_lock(&state->mutex);
    if (result != 0) {
        return result;
    }
    state->arrivals++;
    if (state->arrivals == WORKERS) {
        state->released = 1;
        result = pthread_cond_broadcast(&state->condition);
    } else {
        while (!state->released) {
            result = pthread_cond_wait(&state->condition, &state->mutex);
            if (result != 0) {
                break;
            }
        }
    }
    int unlock_result = pthread_mutex_unlock(&state->mutex);
    return result != 0 ? result : unlock_result;
}

static void *worker(void *argument)
{
    struct job *job = argument;
    struct state *state = job->state;
    atomic_fetch_add_explicit(&state->total, state->n + job->id, memory_order_relaxed);
    if (barrier_wait(state) != 0) {
        worker_failed();
    }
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

    struct state state = {
        .n = n,
        .arrivals = 0,
        .released = 0,
    };
    atomic_init(&state.total, 0);
    if (pthread_mutex_init(&state.mutex, NULL) != 0
        || pthread_cond_init(&state.condition, NULL) != 0) {
        worker_failed();
    }
    pthread_t threads[WORKERS];
    struct job jobs[WORKERS];
    for (int i = 0; i < WORKERS; ++i) {
        jobs[i] = (struct job){.state = &state, .id = i};
        if (pthread_create(&threads[i], NULL, worker, &jobs[i]) != 0) {
            worker_failed();
        }
    }
    for (int i = 0; i < WORKERS; ++i) {
        if (pthread_join(threads[i], NULL) != 0) {
            worker_failed();
        }
    }

    printf("%d %d\n", jobs[0].seen, jobs[1].seen);
    pthread_cond_destroy(&state.condition);
    pthread_mutex_destroy(&state.mutex);
    return 0;
}
