/* Applies a configured transform to an integer using a callback and context.
 * The scale context doubles the value. The clamp context limits it to 0–100. */

#include <stdio.h>
#include <string.h>

struct scale_config {
    int factor;
};

struct clamp_config {
    int minimum;
    int maximum;
};

typedef int (*transform)(const void *, int);

static int scale(const void *context, int value)
{
    const struct scale_config *config = context;
    return value * config->factor;
}

static int clamp(const void *context, int value)
{
    const struct clamp_config *config = context;
    if (value < config->minimum)
        return config->minimum;
    if (value > config->maximum)
        return config->maximum;
    return value;
}

int main(void)
{
    char command[6];
    int value;
    if (scanf("%5s %8d", command, &value) != 2) {
        puts("invalid");
        return 0;
    }

    struct scale_config scaling = {.factor = 2};
    struct clamp_config limits = {.minimum = 0, .maximum = 100};
    transform apply;
    const void *context;
    if (strcmp(command, "scale") == 0) {
        apply = scale;
        context = &scaling;
    } else if (strcmp(command, "clamp") == 0) {
        apply = clamp;
        context = &limits;
    } else {
        puts("invalid");
        return 0;
    }
    printf("%d\n", apply(context, value));
    return 0;
}
