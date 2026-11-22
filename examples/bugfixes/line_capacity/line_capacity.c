#include <stdio.h>

int main(void)
{
    char field[5];
    if (fgets(field, sizeof field, stdin))
        fputs(field, stdout);
    return 0;
}
