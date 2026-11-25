/* The producer closes a queue and the consumer drains pending items before exiting.
 * Reads a count from 0 to 8 and prints the results after joining workers. */

#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>

enum { WORKERS = 2 };

struct state {
    int n;
    pthread_mutex_t lock;
    pthread_cond_t changed;
    int items[8];
    int read_index;
    int written;
    int closed;
};

struct job {
    struct state *state;
    int id;
    int count;
    int sum;
};

static void *worker(void *argument)
{
    struct job *job = argument;
    struct state *state = job->state;
    if (job->id == 0) {
        for (int i = 1; i <= state->n; ++i) {
            pthread_mutex_lock(&state->lock);
            state->items[state->written++] = i;
            pthread_cond_signal(&state->changed);
            pthread_mutex_unlock(&state->lock);
        }
        pthread_mutex_lock(&state->lock);
        state->closed = 1;
        pthread_cond_signal(&state->changed);
        pthread_mutex_unlock(&state->lock);
    } else {
        for (;;) {
            pthread_mutex_lock(&state->lock);
            while (state->read_index == state->written && !state->closed)
                pthread_cond_wait(&state->changed, &state->lock);
            if (state->read_index == state->written) {
                pthread_mutex_unlock(&state->lock);
                break;
            }
            job->sum += state->items[state->read_index++];
            ++job->count;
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

    struct state state = {.n = n, .lock = PTHREAD_MUTEX_INITIALIZER, .changed = PTHREAD_COND_INITIALIZER};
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

    printf("%d %d\n", jobs[1].count, jobs[1].sum);
    pthread_cond_destroy(&state.changed);
    pthread_mutex_destroy(&state.lock);
    return 0;
}
