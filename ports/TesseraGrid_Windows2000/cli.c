/* SPDX-License-Identifier: MIT */
#include "analysis.h"
#include <errno.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
static Grid g, other;
static Cycle cycle;
static int number(const char *s, unsigned long lo, unsigned long hi, unsigned long *v) {
    char *end;
    if (*s < '0' || *s > '9')
        return 0;
    errno = 0;
    *v = strtoul(s, &end, 10);
    return !errno && !*end && *v >= lo && *v <= hi;
}
static void csv(FILE *f, const Grid *a, const Grid *b) {
    Metrics m;
    measure(a, &m);
    fprintf(f, "%lu,%lu,%.9f", a->gen, m.population, m.entropy);
    if (b)
        fprintf(f, ",%lu", distance(a, b));
    fputc('\n', f);
}
int main(int argc, char **argv) {
    unsigned long w = 100, h = 100, mode = LIFE, steps = 0, seed = 1, density = 25, rule = 110, i,
                  boundary = 0, workers = 1;
    int random = 0, diverge = 0, detect = 0, j;
    const char *load = 0, *save = 0, *output = 0;
    FILE *f = stdout;
    for (j = 1; j < argc; ++j) {
        const char *arg = argv[j];
        if (!strcmp(arg, "--help")) {
            puts("TesseraGrid 2000 CLI\n--mode 0-10 --width N --height N --steps "
                 "N\n--seed N "
                 "--density N --rule 0-255 --boundary 0-2\n--randomize --divergence "
                 "--load FILE "
                 "--save FILE --analysis-csv FILE\n--list-modes --workers 1|2 "
                 "--cycle");
            return 0;
        }
        if (!strcmp(arg, "--list-modes")) {
            for (i = 0; i < MODES; ++i)
                printf("%lu %s\n", i, mode_names[i]);
            return 0;
        }
        if (!strcmp(arg, "--randomize")) {
            random = 1;
            continue;
        }
        if (!strcmp(arg, "--divergence")) {
            diverge = 1;
            continue;
        }
        if (!strcmp(arg, "--cycle")) {
            detect = 1;
            continue;
        }
        if (++j >= argc)
            goto invalid;
        if (!strcmp(arg, "--load"))
            load = argv[j];
        else if (!strcmp(arg, "--save"))
            save = argv[j];
        else if (!strcmp(arg, "--analysis-csv"))
            output = argv[j];
        else if (!strcmp(arg, "--mode") && number(argv[j], 0, MODES - 1, &mode)) {
        } else if (!strcmp(arg, "--workers") && number(argv[j], 1, 2, &workers)) {
        } else if (!strcmp(arg, "--width") && number(argv[j], 16, MAX_SIDE, &w)) {
        } else if (!strcmp(arg, "--height") && number(argv[j], 16, MAX_SIDE, &h)) {
        } else if (!strcmp(arg, "--steps") && number(argv[j], 0, 10000, &steps)) {
        } else if (!strcmp(arg, "--seed") && number(argv[j], 0, 0xffffffffUL, &seed)) {
            random = 1;
        } else if (!strcmp(arg, "--density") && number(argv[j], 0, 100, &density)) {
            random = 1;
        } else if (!strcmp(arg, "--rule") && number(argv[j], 0, 255, &rule)) {
            mode = ELEMENTARY;
        } else if (!strcmp(arg, "--boundary") && number(argv[j], 0, 2, &boundary)) {
        } else
            goto invalid;
    }
    reset(&g, (unsigned)mode, (unsigned)w, (unsigned)h);
    g.boundary = (unsigned)boundary;
    g.rule = (unsigned)rule;
    if (load) {
        if (!load_grid(&g, load)) {
            fputs("Invalid session\n", stderr);
            return 1;
        }
    } else if (random)
        randomize(&g, seed, (unsigned)density);
    else
        pattern(&g, 0);
    if ((double)steps * g.w * g.h * (diverge ? 2 : 1) > 100000000.0)
        goto invalid;
    if (diverge) {
        other = g;
        i = (g.h / 2) * g.w + g.w / 2;
        if (g.mode == ELEMENTARY)
            i = g.row * g.w + g.w / 2;
        other.cells[i] = (unsigned char)!other.cells[i];
        recount(&other);
    }
    if (output) {
        f = fopen(output, "w");
        if (!f) {
            perror(output);
            return 1;
        }
    }
    fprintf(f, "generation,nonzero,entropy%s\n", diverge ? ",hamming" : "");
    csv(f, &g, diverge ? &other : 0);
    if (detect)
        cycle_begin(&cycle, &g);
    for (i = 0; i < steps; ++i) {
        step_workers(&g, (unsigned)workers);
        if (diverge)
            step_workers(&other, (unsigned)workers);
        csv(f, &g, diverge ? &other : 0);
        if (detect)
            cycle_observe(&cycle, &g);
    }
    if (detect)
        fprintf(stderr, "Cycle period: %lu (0 = not detected)\n", cycle.period);
    if (ferror(f)) {
        if (output)
            fclose(f);
        return 1;
    }
    if (output && fclose(f))
        return 1;
    if (save && !save_grid(&g, save)) {
        fputs("Save failed\n", stderr);
        return 1;
    }
    return 0;
invalid:
    fputs("Invalid arguments or work limit exceeded; use --help\n", stderr);
    return 1;
}
