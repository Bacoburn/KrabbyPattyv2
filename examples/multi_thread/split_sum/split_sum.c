/* Two workers sum disjoint halves of the sequence from zero up to input.
 * Reads a count from 0 to 8 and prints the results after joining workers. */

#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>

enum { WORKERS = 2 };

struct state {
    int n;
    int values[8];
};

struct job {
    struct state *state;
    int id;
    int value;
};

static void *worker(void *argument)
{
    struct job *job = argument;
    struct state *state = job->state;
    int middle = state->n / 2;
    int start = job->id == 0 ? 0 : middle;
    int end = job->id == 0 ? middle : state->n;
    for (int i = start; i < end; ++i)
        job->value += state->values[i];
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
    for (int i = 0; i < n; ++i)
        state.values[i] = i;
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

    printf("%d\n", jobs[0].value + jobs[1].value);
    return 0;
}
