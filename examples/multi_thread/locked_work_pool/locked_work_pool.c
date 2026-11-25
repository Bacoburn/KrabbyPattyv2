/* Three workers claim jobs from a shared queue and store independent results.
 * Reads a count from 0 to 8 and prints the results after joining workers. */

#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>

enum { WORKERS = 3 };

struct state {
    int n;
    pthread_mutex_t lock;
    int next;
    int squares[8];
};

struct job {
    struct state *state;
    int id;
};

static void *worker(void *argument)
{
    struct job *job = argument;
    struct state *state = job->state;
    for (;;) {
        pthread_mutex_lock(&state->lock);
        if (state->next == state->n) {
            pthread_mutex_unlock(&state->lock);
            break;
        }
        int index = state->next++;
        pthread_mutex_unlock(&state->lock);
        state->squares[index] = index * index;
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

    struct state state = {.n = n, .lock = PTHREAD_MUTEX_INITIALIZER};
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

    for (int i = 0; i < n; ++i)
        printf("%s%d", i == 0 ? "" : " ", state.squares[i]);
    putchar('\n');
    pthread_mutex_destroy(&state.lock);
    return 0;
}
