/* Reads a count from 0 to 100. A producer sends the numbers 1 through count
 * through a four-slot queue, and the consumer prints them in FIFO order. */

#include <pthread.h>
#include <stdio.h>

enum { CAPACITY = 4 };

struct queue {
    pthread_mutex_t lock;
    pthread_cond_t readable;
    pthread_cond_t writable;
    int items[CAPACITY];
    size_t head;
    size_t length;
    int count;
};

static void *produce(void *context)
{
    struct queue *queue = context;
    for (int value = 1; value <= queue->count; value++) {
        pthread_mutex_lock(&queue->lock);
        while (queue->length == CAPACITY)
            pthread_cond_wait(&queue->writable, &queue->lock);

        size_t tail = (queue->head + queue->length) % CAPACITY;
        queue->items[tail] = value;
        queue->length++;
        pthread_cond_signal(&queue->readable);
        pthread_mutex_unlock(&queue->lock);
    }
    return NULL;
}

static int consume(struct queue *queue)
{
    pthread_mutex_lock(&queue->lock);
    while (queue->length == 0)
        pthread_cond_wait(&queue->readable, &queue->lock);

    int value = queue->items[queue->head];
    queue->head = (queue->head + 1) % CAPACITY;
    queue->length--;
    pthread_cond_signal(&queue->writable);
    pthread_mutex_unlock(&queue->lock);
    return value;
}

static void destroy_queue(struct queue *queue)
{
    pthread_cond_destroy(&queue->writable);
    pthread_cond_destroy(&queue->readable);
    pthread_mutex_destroy(&queue->lock);
}

int main(void)
{
    int count;
    if (scanf("%4d", &count) != 1 || count < 0 || count > 100) {
        puts("invalid");
        return 0;
    }

    struct queue queue = {
        .lock = PTHREAD_MUTEX_INITIALIZER,
        .readable = PTHREAD_COND_INITIALIZER,
        .writable = PTHREAD_COND_INITIALIZER,
        .count = count,
    };
    pthread_t producer;
    if (pthread_create(&producer, NULL, produce, &queue) != 0) {
        destroy_queue(&queue);
        fputs("worker failed\n", stderr);
        return 1;
    }

    for (int i = 0; i < count; i++)
        printf("%s%d", i == 0 ? "" : " ", consume(&queue));
    putchar('\n');

    if (pthread_join(producer, NULL) != 0) {
        fputs("worker failed\n", stderr);
        return 1;
    }
    destroy_queue(&queue);
    return 0;
}
