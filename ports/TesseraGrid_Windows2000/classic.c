/* SPDX-License-Identifier: MIT */
#include "classic.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#ifdef _WIN32
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#endif
const char *mode_names[MODES] = {"Conway Life",   "HighLife",   "Brian's Brain", "Wireworld",
                                 "Langton's Ant", "Custom B/S", "Generations",   "Hexagonal Life",
                                 "Immigration",   "Rainbow",    "Elementary 1D"};
static unsigned char next[MAX_CELLS];
static Grid incoming;
unsigned maxstate(const Grid *g) {
    switch (g->mode) {
    case BRAIN:
        return 2;
    case WIRE:
    case IMMIGRATION:
        return 3;
    case RAINBOW:
        return 6;
    case GENERATIONS:
        return g->states - 1;
    default:
        return 1;
    }
}
void recount(Grid *g) {
    unsigned long i, n = (unsigned long)g->w * g->h;
    g->pop = 0;
    for (i = 0; i < n; i++)
        if (g->cells[i])
            g->pop++;
}
void clear(Grid *g) {
    memset(g->cells, 0, sizeof(g->cells));
    g->gen = g->pop = 0;
    g->row = 0;
    g->ax = g->w / 2;
    g->ay = g->h / 2;
    g->heading = 0;
}
void reset(Grid *g, unsigned mode, unsigned w, unsigned h) {
    g->w = w;
    g->h = h;
    g->mode = mode;
    g->boundary = 0;
    g->birth = 8;
    g->survive = 12;
    g->states = 8;
    g->rule = 110;
    g->seed = 1;
    clear(g);
}
static int resolve(int x, int n, unsigned b) {
    if (x >= 0 && x < n)
        return x;
    if (b == 1)
        return -1;
    if (b == 2)
        return x < 0 ? 0 : n - 1;
    return x < 0 ? n - 1 : 0;
}
static unsigned get(const Grid *g, int x, int y) {
    unsigned b = g->mode == HEX ? 0 : g->boundary;
    x = resolve(x, g->w, b);
    y = resolve(y, g->h, b);
    return x < 0 || y < 0 ? 0 : g->cells[y * g->w + x];
}
static void evolve_rows(const Grid *g, int start, int end) {
    int x, y, dx, dy;
    unsigned s, n, v, k, ones, twos, sum;
    unsigned long i;
    for (y = start; y < end; y++)
        for (x = 0; x < (int)g->w; x++) {
            i = y * g->w + x;
            s = g->cells[i];
            n = ones = twos = sum = 0;
            for (dy = -1; dy <= 1; dy++)
                for (dx = -1; dx <= 1; dx++) {
                    if (!dx && !dy)
                        continue;
                    if (g->mode == HEX && dy && dx == ((y & 1) ? -1 : 1))
                        continue;
                    k = get(g, x + dx, y + dy);
                    if (k == 1)
                        ones++;
                    if (k == 2)
                        twos++;
                    sum += k;
                    if (g->mode == WIRE)
                        n += k == 1;
                    else if (g->mode == BRAIN || g->mode == GENERATIONS)
                        n += k == 1;
                    else
                        n += k != 0;
                }
            switch (g->mode) {
            case WIRE:
                v = s == 1 ? 2 : s == 2 ? 3 : s == 3 && (n == 1 || n == 2) ? 1 : s;
                break;
            case BRAIN:
                v = s == 1 ? 2 : s == 2 ? 0 : n == 2;
                break;
            case CUSTOM:
                v = ((s ? g->survive : g->birth) >> n) & 1;
                break;
            case GENERATIONS:
                v = !s                  ? (g->birth >> n) & 1
                    : s == 1            ? ((g->survive >> n) & 1 ? 1 : 2)
                    : s + 1 < g->states ? s + 1
                                        : 0;
                break;
            case HEX:
                v = s ? (n == 3 || n == 4) : n == 2;
                break;
            case IMMIGRATION:
                v = s        ? (n == 2 || n == 3 ? s : 0)
                    : n == 3 ? (ones >= 2              ? 1
                                : twos >= 2            ? 2
                                : n - ones - twos >= 2 ? 3
                                                       : 1)
                             : 0;
                break;
            case RAINBOW:
                v = s ? (n == 2 || n == 3 ? s : 0) : n == 3 ? sum / 3 : 0;
                break;
            default:
                v = s ? (n == 2 || n == 3) : n == 3 || (g->mode == HIGHLIFE && n == 6);
                break;
            }
            next[i] = (unsigned char)v;
        }
}

#ifdef _WIN32
typedef struct {
    const Grid *grid;
    int first, end;
} RowJob;

static DWORD WINAPI row_worker(LPVOID arg) {
    RowJob *job = (RowJob *)arg;
    evolve_rows(job->grid, job->first, job->end);
    return 0;
}
#endif

/* Synchronous, serialized calls. Workers only write disjoint output rows. */
unsigned step_workers(Grid *g, unsigned workers) {
    unsigned used = 1;
    int x;
    unsigned s, a, b, c;
    unsigned long i, size = (unsigned long)g->w * g->h;
    if (g->mode == ANT) {
        i = g->ay * g->w + g->ax;
        s = g->cells[i];
        g->cells[i] = (unsigned char)!s;
        g->heading = (g->heading + (s ? 3 : 1)) & 3;
        if (g->heading == 0)
            g->ay = (g->ay + g->h - 1) % g->h;
        if (g->heading == 1)
            g->ax = (g->ax + 1) % g->w;
        if (g->heading == 2)
            g->ay = (g->ay + 1) % g->h;
        if (g->heading == 3)
            g->ax = (g->ax + g->w - 1) % g->w;
    } else if (g->mode == ELEMENTARY) {
        for (x = 0; x < (int)g->w; x++) {
            a = get(g, x - 1, g->row) != 0;
            b = get(g, x, g->row) != 0;
            c = get(g, x + 1, g->row) != 0;
            next[x] = (unsigned char)((g->rule >> ((a << 2) | (b << 1) | c)) & 1);
        }
        if (g->row + 1 == g->h)
            memmove(g->cells, g->cells + g->w, size - g->w);
        else
            g->row++;
        memcpy(g->cells + g->row * g->w, next, g->w);
    } else {
#ifdef _WIN32
        if (workers == 2 && size >= 16384UL) {
            RowJob job;
            HANDLE thread;
            job.grid = g;
            job.first = 0;
            job.end = g->h / 2;
            thread = CreateThread(NULL, 0, row_worker, &job, 0, NULL);
            if (thread) {
                evolve_rows(g, job.end, g->h);
                WaitForSingleObject(thread, INFINITE);
                CloseHandle(thread);
                used = 2;
            } else
                evolve_rows(g, 0, g->h);
        } else
#endif
        {
            (void)workers;
            evolve_rows(g, 0, g->h);
        }
        memcpy(g->cells, next, size);
    }
    g->gen++;
    recount(g);
    return used;
}
void step(Grid *g) { step_workers(g, 1); }
static unsigned long rng(unsigned long *s) {
    *s = (*s * 1664525UL + 1013904223UL) & 0xffffffffUL;
    return *s;
}
void randomize(Grid *g, unsigned long seed, unsigned density) {
    unsigned long i, n;
    unsigned m;
    clear(g);
    g->seed = seed;
    n = g->mode == ELEMENTARY ? g->w : (unsigned long)g->w * g->h;
    m = (g->mode == IMMIGRATION || g->mode == RAINBOW) ? maxstate(g) : 1;
    for (i = 0; i < n; i++)
        if (rng(&seed) % 100 < density)
            g->cells[i] = (unsigned char)(1 + ((rng(&seed) >> 16) % m));
    recount(g);
}
static void put(Grid *g, int x, int y, unsigned s) {
    if (x >= 0 && y >= 0 && x < (int)g->w && y < (int)g->h)
        g->cells[y * g->w + x] = (unsigned char)s;
}
void pattern(Grid *g, unsigned p) {
    int x = g->w / 2, y = g->h / 2, i, j;
    clear(g);
    if (g->mode == ELEMENTARY) {
        put(g, x, 0, 1);
        recount(g);
        return;
    }
    if (p == 4) {
        g->mode = WIRE;
        for (i = -8; i <= 8; i++) {
            j = 8 - abs(i);
            put(g, x + i, y + j, 3);
            put(g, x + i, y - j, 3);
        }
        put(g, x - 8, y, 1);
        put(g, x - 7, y + 1, 2);
    } else if (p == 3) {
        for (i = 0; i < 10; i++)
            if (i != 4 && i != 5)
                put(g, x + i - 5, y, 1);
    } else if (p == 2) {
        put(g, x, y, 1);
        put(g, x + 1, y, 1);
        put(g, x, y + 1, 1);
        put(g, x + 1, y + 1, 1);
    } else if (p == 1) {
        for (i = -1; i <= 1; i++)
            put(g, x + i, y, 1);
    } else {
        put(g, x, y - 1, 1);
        put(g, x + 1, y, 1);
        put(g, x - 1, y + 1, 1);
        put(g, x, y + 1, 1);
        put(g, x + 1, y + 1, 1);
    }
    recount(g);
}
int parse_rule(const char *s, unsigned *b, unsigned *v) {
    unsigned a = 0, z = 0;
    int stage = 0;
    for (; *s; s++) {
        if ((*s == 'B' || *s == 'b') && stage == 0)
            stage = 1;
        else if ((*s == 'S' || *s == 's') && stage == 1)
            stage = 2;
        else if (*s == '/' || *s == ' ')
            continue;
        else if (*s >= '0' && *s <= '8' && stage) {
            if (stage == 1)
                a |= 1U << (*s - '0');
            else
                z |= 1U << (*s - '0');
        } else
            return 0;
    }
    if (stage != 2)
        return 0;
    *b = a;
    *v = z;
    return 1;
}
int save_grid(const Grid *g, const char *path) {
    FILE *f = fopen(path, "wb");
    int ok;
    if (!f)
        return 0;
    ok = fprintf(f, "TGC2\n%u %u %u %u %u %u %u %u %u %u %u %u %lu %lu\n", g->w, g->h, g->mode,
                 g->boundary, g->birth, g->survive, g->states, g->rule, g->row, g->ax, g->ay,
                 g->heading, g->gen, g->seed) > 0;
    if (fwrite(g->cells, 1, (unsigned long)g->w * g->h, f) != (unsigned long)g->w * g->h)
        ok = 0;
    if (fclose(f) != 0)
        ok = 0;
    return ok;
}
int load_grid(Grid *g, const char *path) {
    FILE *f = fopen(path, "rb");
    char tag[8], line[256];
    unsigned long i, n;
    Grid *t = &incoming;
    int ok = 0, legacy;
    if (!f)
        return 0;
    memset(t, 0, sizeof(*t));
    if (!fgets(tag, sizeof(tag), f))
        goto done;
    legacy = !strcmp(tag, "TGC1\n");
    if (!legacy && strcmp(tag, "TGC2\n"))
        goto done;
    if (!fgets(line, sizeof(line), f) ||
        sscanf(line, "%u %u %u %u %u %u %u %u %u %u %u %u %lu %lu", &t->w, &t->h, &t->mode,
               &t->boundary, &t->birth, &t->survive, &t->states, &t->rule, &t->row, &t->ax, &t->ay,
               &t->heading, &t->gen, &t->seed) != 14)
        goto done;
    if (t->w < 16 || t->h < 16 || t->w > MAX_SIDE || t->h > MAX_SIDE || t->mode >= MODES ||
        t->boundary > 2 || t->birth > 511 || t->survive > 511 || t->states < 3 || t->states > 16 ||
        t->rule > 255 || t->row >= t->h || t->ax >= t->w || t->ay >= t->h || t->heading > 3)
        goto done;
    n = (unsigned long)t->w * t->h;
    if (fread(t->cells, 1, n, f) != n)
        goto done;
    for (i = 0; i < n; i++)
        if (t->cells[i] > maxstate(t))
            goto done;
    if (fgetc(f) != EOF || ferror(f))
        goto done;
    if (legacy && t->mode == WIRE)
        for (i = 0; i < n; i++)
            if (t->cells[i])
                t->cells[i] = (unsigned char)(t->cells[i] == 1 ? 3 : t->cells[i] - 1);
    recount(t);
    *g = *t;
    ok = 1;
done:
    fclose(f);
    return ok;
}
