/* SPDX-License-Identifier: MIT */
#include "analysis.h"
#include <math.h>
#include <string.h>
void measure(const Grid *g, Metrics *m) {
    unsigned x, y, i;
    double p;
    memset(m, 0, sizeof(*m));
    m->min_x = g->w;
    m->min_y = g->h;
    for (y = 0; y < g->h; ++y)
        for (x = 0; x < g->w; ++x) {
            i = g->cells[y * g->w + x];
            ++m->counts[i];
            if (!i)
                continue;
            ++m->population;
            if (x < m->min_x)
                m->min_x = x;
            if (y < m->min_y)
                m->min_y = y;
            if (x > m->max_x)
                m->max_x = x;
            if (y > m->max_y)
                m->max_y = y;
        }
    for (i = 0; i < 16; ++i)
        if (m->counts[i]) {
            p = (double)m->counts[i] / (g->w * g->h);
            m->entropy -= p * log(p) / log(2.0);
        }
}
unsigned long distance(const Grid *a, const Grid *b) {
    unsigned long i, n = 0;
    if (a->w != b->w || a->h != b->h)
        return (unsigned long)-1;
    for (i = 0; i < (unsigned long)a->w * a->h; ++i)
        n += a->cells[i] != b->cells[i];
    return n;
}
int same_state(const Grid *a, const Grid *b) {
    if (a->mode != b->mode || a->boundary != b->boundary || a->birth != b->birth ||
        a->survive != b->survive || a->rule != b->rule || a->states != b->states)
        return 0;
    if (a->mode == ANT && (a->ax != b->ax || a->ay != b->ay || a->heading != b->heading))
        return 0;
    if (a->mode == ELEMENTARY && a->row != b->row)
        return 0;
    return distance(a, b) == 0;
}

/* Brent's checkpoint algorithm. Compare actual state, not just a hash.
 * Call once for every successive generation of an unchanged rule set. */
void cycle_begin(Cycle *c, const Grid *g) {
    c->checkpoint = *g;
    c->power = 1;
    c->span = c->period = 0;
}
unsigned long cycle_observe(Cycle *c, const Grid *g) {
    if (c->period)
        return c->period;
    ++c->span;
    if (same_state(&c->checkpoint, g))
        return c->period = c->span;
    if (c->span == c->power) {
        c->checkpoint = *g;
        if (c->power <= 0x7fffffffUL)
            c->power *= 2;
        c->span = 0;
    }
    return 0;
}
