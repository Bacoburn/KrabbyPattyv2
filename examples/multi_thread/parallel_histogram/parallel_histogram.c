/* Two workers count separate portions of an integer sequence before reducing their histograms.
 * Reads a count from 0 to 8 and prints the results after joining workers. */

#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>

enum { WORKERS = 2 };

struct state {
    int n;
};

struct job {
    struct state *state;
    int id;
    int bins[3];
};

static void *worker(void *argument)
{
    struct job *job = argument;
    struct state *state = job->state;
    for (int i = job->id; i < state->n; i += WORKERS)
        ++job->bins[i % 3];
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

    for (int i = 0; i < 3; ++i)
        printf("%s%d", i == 0 ? "" : " ", jobs[0].bins[i] + jobs[1].bins[i]);
    putchar('\n');
    return 0;
}
