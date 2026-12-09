/* SPDX-License-Identifier: MIT */
#include "history.h"
#include <stdlib.h>
#include <string.h>
void history_clear(History *h) {
    unsigned i;
    for (i = 0; i < h->count; ++i)
        free(h->items[i]);
    memset(h, 0, sizeof(*h));
}
int history_push(History *h, const Grid *g) {
    Grid *copy = (Grid *)malloc(sizeof(Grid));
    if (!copy)
        return 0;
    *copy = *g;
    while (h->count && h->count > h->pos + 1)
        free(h->items[--h->count]);
    if (h->count == HISTORY_LIMIT) {
        free(h->items[0]);
        memmove(h->items, h->items + 1, (HISTORY_LIMIT - 1) * sizeof(Grid *));
        --h->count;
    }
    h->pos = h->count;
    h->items[h->count++] = copy;
    return 1;
}
int history_move(History *h, Grid *g, int delta) {
    int target = (int)h->pos + delta;
    if (target < 0 || target >= (int)h->count)
        return 0;
    h->pos = (unsigned)target;
    *g = *h->items[h->pos];
    return 1;
}
