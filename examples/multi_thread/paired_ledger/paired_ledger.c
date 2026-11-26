/* Two workers compete for a finite set of credits and record successful withdrawals.
 * Reads a count from 0 to 8 and prints the results after joining workers. */

#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>

enum { WORKERS = 2 };

struct state {
    int n;
    pthread_mutex_t lock;
    int balance;
    int successful;
};

struct job {
    struct state *state;
    int id;
};

static void *worker(void *argument)
{
    struct job *job = argument;
    struct state *state = job->state;
    for (int i = 0; i < state->n; ++i) {
        pthread_mutex_lock(&state->lock);
        if (state->balance > 0) {
            --state->balance;
            ++state->successful;
        }
        pthread_mutex_unlock(&state->lock);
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

    struct state state = {.n = n, .lock = PTHREAD_MUTEX_INITIALIZER, .balance = n};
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

    printf("%d %d\n", state.balance, state.successful);
    pthread_mutex_destroy(&state.lock);
    return 0;
}
