/* SPDX-License-Identifier: MIT */
#ifndef TG_ANALYSIS_H
#define TG_ANALYSIS_H
#include "classic.h"
typedef struct {
    unsigned long counts[16], population;
    unsigned min_x, min_y, max_x, max_y;
    double entropy;
} Metrics;
void measure(const Grid *g, Metrics *m);
unsigned long distance(const Grid *a, const Grid *b);
int same_state(const Grid *a, const Grid *b);
typedef struct {
    Grid checkpoint;
    unsigned long power, span, period;
} Cycle;
void cycle_begin(Cycle *c, const Grid *g);
unsigned long cycle_observe(Cycle *c, const Grid *g);
#endif
