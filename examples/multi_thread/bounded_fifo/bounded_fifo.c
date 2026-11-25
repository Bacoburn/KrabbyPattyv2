/* One producer queues consecutive integers and a consumer drains a two-slot FIFO.
 * Reads a count from 0 to 8 and prints the results after joining workers. */

#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>

enum { WORKERS = 2 };

struct state {
    int n;
    pthread_mutex_t lock;
    pthread_cond_t readable;
    pthread_cond_t writable;
    int queue[2];
    int head;
    int size;
    int received[8];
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
        if (job->id == 0) {
            while (state->size == 2)
                pthread_cond_wait(&state->writable, &state->lock);
            state->queue[(state->head + state->size) % 2] = i + 1;
            ++state->size;
            pthread_cond_signal(&state->readable);
        } else {
            while (state->size == 0)
                pthread_cond_wait(&state->readable, &state->lock);
            state->received[i] = state->queue[state->head];
            state->head = (state->head + 1) % 2;
            --state->size;
            pthread_cond_signal(&state->writable);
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

    struct state state = {.n = n, .lock = PTHREAD_MUTEX_INITIALIZER, .readable = PTHREAD_COND_INITIALIZER, .writable = PTHREAD_COND_INITIALIZER};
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
        printf("%s%d", i == 0 ? "" : " ", state.received[i]);
    putchar('\n');
    pthread_cond_destroy(&state.readable);
    pthread_cond_destroy(&state.writable);
    pthread_mutex_destroy(&state.lock);
    return 0;
}
