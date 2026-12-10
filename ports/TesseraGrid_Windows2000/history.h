/* SPDX-License-Identifier: MIT */
#ifndef TG_HISTORY_H
#define TG_HISTORY_H
#include "classic.h"
#define HISTORY_LIMIT 100
typedef struct {
    Grid *items[HISTORY_LIMIT];
    unsigned count, pos;
} History;
void history_clear(History *h);
int history_push(History *h, const Grid *g);
int history_move(History *h, Grid *g, int delta);
#endif
