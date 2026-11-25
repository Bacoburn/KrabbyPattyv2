/* Three workers each claim one unique consecutive ticket from an atomic dispenser.
 * Reads a count from 0 to 8 and prints the results after joining workers. */

#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#include <stdatomic.h>

enum { WORKERS = 3 };

struct state {
    int n;
    atomic_int next;
};

struct job {
    struct state *state;
    int id;
    int ticket;
};

static void *worker(void *argument)
{
    struct job *job = argument;
    struct state *state = job->state;
    job->ticket = atomic_fetch_add_explicit(&state->next, 1, memory_order_relaxed);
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
    atomic_init(&state.next, n);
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

    int tickets[] = {jobs[0].ticket, jobs[1].ticket, jobs[2].ticket};
    for (int i = 0; i < 3; ++i) {
        for (int j = i + 1; j < 3; ++j) {
            if (tickets[i] > tickets[j]) {
                int swap = tickets[i];
                tickets[i] = tickets[j];
                tickets[j] = swap;
            }
        }
    }
    printf("%d %d %d\n", tickets[0], tickets[1], tickets[2]);
    return 0;
}
