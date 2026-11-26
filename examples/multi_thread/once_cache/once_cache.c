/* Two workers access a lazily initialized cache and main verifies how often it initialized.
 * Reads a count from 0 to 8 and prints the results after joining workers. */

#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>

enum { WORKERS = 2 };

struct state {
    int n;
    pthread_once_t once;
};

struct job {
    struct state *state;
    int id;
    int value;
};

static int seed;
static int cache;
static int initializations;

static void initialize(void)
{
    cache = 5 + seed * seed;
    ++initializations;
}

static void *worker(void *argument)
{
    struct job *job = argument;
    struct state *state = job->state;
    pthread_once(&state->once, initialize);
    job->value = cache;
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

    struct state state = {.n = n, .once = PTHREAD_ONCE_INIT};
    seed = n;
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

    printf("%d %d %d\n", jobs[0].value, jobs[1].value, initializations);
    return 0;
}
