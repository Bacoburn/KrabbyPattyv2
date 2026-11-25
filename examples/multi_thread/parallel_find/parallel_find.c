/* Two workers search interleaved indices and publish the lowest match.
 * Reads a count from 0 to 8 and prints the results after joining workers. */

#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>

enum { WORKERS = 2 };

struct state {
    int n;
    pthread_mutex_t lock;
    int best;
};

struct job {
    struct state *state;
    int id;
};

static void *worker(void *argument)
{
    struct job *job = argument;
    struct state *state = job->state;
    for (int i = job->id; i < state->n; i += WORKERS) {
        if (i % 3 == 1) {
            pthread_mutex_lock(&state->lock);
            if (state->best < 0 || i < state->best)
                state->best = i;
            pthread_mutex_unlock(&state->lock);
        }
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

    struct state state = {.n = n, .lock = PTHREAD_MUTEX_INITIALIZER, .best = -1};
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

    printf("%d\n", state.best);
    pthread_mutex_destroy(&state.lock);
    return 0;
}
