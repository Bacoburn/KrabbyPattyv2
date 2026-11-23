/* Displays a sensor result encoded as 0 (missing), 1 TEMPERATURE, or 2 ERROR.
 * The C tag determines which member of the union carries the payload. */

#include <stdio.h>

enum reading_kind {
    MISSING,
    TEMPERATURE,
    SENSOR_ERROR,
};

struct reading {
    enum reading_kind kind;
    union {
        int temperature;
        int error_code;
    } data;
};

int main(void)
{
    int tag;
    if (scanf("%3d", &tag) != 1 || tag < MISSING || tag > SENSOR_ERROR) {
        puts("invalid");
        return 0;
    }
    struct reading reading = {.kind = (enum reading_kind)tag};
    switch (reading.kind) {
    case MISSING:
        puts("missing");
        break;
    case TEMPERATURE:
        if (scanf("%8d", &reading.data.temperature) == 1)
            printf("reading %d\n", reading.data.temperature);
        else
            puts("invalid");
        break;
    case SENSOR_ERROR:
        if (scanf("%8d", &reading.data.error_code) == 1)
            printf("error %d\n", reading.data.error_code);
        else
            puts("invalid");
        break;
    }
    return 0;
}
