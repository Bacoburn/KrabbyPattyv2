/* Return a callback with a stack context.
 * C mode 0 is the defined demo path. Mode 1 intentionally contains undefined behavior. */

#include <stdio.h>
#include <stdlib.h>

struct config {
    int offset;
};

struct task {
    int (*run)(int, const struct config *);
    const struct config *context;
};

static int apply(int value, const struct config *config)
{
    return value + config->offset;
}

static struct task make_task(void)
{
    struct config local = {.offset = 5};
    return (struct task){.run = apply, .context = &local};
}

static int compute(int value, int mode)
{
    struct config stable = {.offset = 5};
    struct task task = {.run = apply, .context = &stable};
    if (mode == 1) {
        task = make_task();
    }
    return task.run(value, task.context);
}

static int parse_arg(const char *text, int minimum, int maximum, int *out)
{
    if (*text != '+' && *text != '-' && (*text < '0' || *text > '9')) {
        return 0;
    }

    char *end;
    long value = strtol(text, &end, 10);
    if (end == text || *end != '\0' || value < minimum || value > maximum) {
        return 0;
    }
    *out = (int)value;
    return 1;
}

int main(int argc, char **argv)
{
    int value, mode;
    if (argc != 3 || !parse_arg(argv[1], -99, 99, &value)
        || !parse_arg(argv[2], 0, 1, &mode)) {
        puts("invalid");
        return 0;
    }

    printf("%d\n", compute(value, mode));
    return 0;
}
