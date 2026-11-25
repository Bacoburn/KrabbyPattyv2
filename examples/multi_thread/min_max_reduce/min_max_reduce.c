/* Two workers reduce the minimum and maximum of separate parts of a signed sequence.
 * Reads a count from 0 to 8 and prints the results after joining workers. */

#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#include <limits.h>

enum { WORKERS = 2 };

struct state {
    int n;
};

struct job {
    struct state *state;
    int id;
    int min;
    int max;
};

static void *worker(void *argument)
{
    struct job *job = argument;
    struct state *state = job->state;
    job->min = INT_MAX;
    job->max = INT_MIN;
    for (int i = job->id; i < state->n; i += WORKERS) {
        int value = 5 - 2 * i;
        if (value < job->min)
            job->min = value;
        if (value > job->max)
            job->max = value;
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

    if (n == 0) {
        putchar('\n');
    } else {
        int min = jobs[0].min < jobs[1].min ? jobs[0].min : jobs[1].min;
        int max = jobs[0].max > jobs[1].max ? jobs[0].max : jobs[1].max;
        printf("%d %d\n", min, max);
    }
    return 0;
}
