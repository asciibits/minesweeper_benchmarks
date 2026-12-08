#define _POSIX_C_SOURCE 200809L

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdbool.h>
#include <time.h>

/* Include Simon Tatham's mines.c directly to access static minesolve() */
#include "../../solvers/puzzles/mines.c"

typedef struct {
    int w;
    int h;
    int n_mines;
    int start_tile;
    bool *mines;
    signed char *counts;
} CorpusEntry;

static int corpus_open(void *vctx, int tile) {
    const CorpusEntry *entry = (const CorpusEntry *)vctx;
    if (entry->mines[tile]) {
        return -1;
    }
    return entry->counts[tile];
}

static void init_square_grid_info(struct grid_info *gi, int w, int h) {
    memset(gi, 0, sizeof(*gi));
    gi->type = MINES_GRID_SQUARE;
    gi->ntiles = w * h;
    gi->nsize = 8;
    gi->neighbours = (int *)malloc((size_t)gi->ntiles * 8 * sizeof(int));
    if (!gi->neighbours) {
        fprintf(stderr, "OOM allocating neighbours\n");
        exit(1);
    }

    static const int dx[8] = {-1, 0, 1, -1, 1, -1, 0, 1};
    static const int dy[8] = {-1, -1, -1, 0, 0, 1, 1, 1};

    for (int y = 0; y < h; y++) {
        for (int x = 0; x < w; x++) {
            int tile = y * w + x;
            int k = 0;
            for (int d = 0; d < 8; d++) {
                int nx = x + dx[d];
                int ny = y + dy[d];
                if (nx >= 0 && nx < w && ny >= 0 && ny < h) {
                    gi->neighbours[tile * 8 + k++] = ny * w + nx;
                }
            }
            while (k < 8) {
                gi->neighbours[tile * 8 + k++] = -1;
            }
        }
    }
}

static CorpusEntry *load_corpus(const char *path, size_t *out_count) {
    FILE *f = fopen(path, "r");
    if (!f) {
        perror("fopen corpus");
        exit(1);
    }

    size_t cap = 1024;
    size_t count = 0;
    CorpusEntry *entries = (CorpusEntry *)malloc(cap * sizeof(CorpusEntry));
    if (!entries) {
        fprintf(stderr, "OOM\n");
        exit(1);
    }

    char *line = NULL;
    size_t line_cap = 0;
    ssize_t nread;

    static const int dx[8] = {-1, 0, 1, -1, 1, -1, 0, 1};
    static const int dy[8] = {-1, -1, -1, 0, 0, 1, 1, 1};

    while ((nread = getline(&line, &line_cap, f)) != -1) {
        char *p = line;
        while (*p == ' ' || *p == '\t' || *p == '\r' || *p == '\n') p++;
        if (*p == '\0') continue;

        if (count == cap) {
            cap *= 2;
            entries = (CorpusEntry *)realloc(entries, cap * sizeof(CorpusEntry));
            if (!entries) {
                fprintf(stderr, "OOM\n");
                exit(1);
            }
        }

        int w = (int)strtol(p, &p, 10);
        int h = (int)strtol(p, &p, 10);
        int m = (int)strtol(p, &p, 10);
        int sx = (int)strtol(p, &p, 10);
        int sy = (int)strtol(p, &p, 10);

        int ntiles = w * h;
        bool *mines = (bool *)calloc((size_t)ntiles, sizeof(bool));
        signed char *counts = (signed char *)calloc((size_t)ntiles, sizeof(signed char));
        if (!mines || !counts) {
            fprintf(stderr, "OOM\n");
            exit(1);
        }

        while (*p != '\0') {
            while (*p == ' ' || *p == '\t' || *p == '\r' || *p == '\n') p++;
            if (*p == '\0') break;
            int mx = (int)strtol(p, &p, 10);
            if (*p == ',') p++;
            int my = (int)strtol(p, &p, 10);
            mines[my * w + mx] = true;
            for (int d = 0; d < 8; d++) {
                int nx = mx + dx[d];
                int ny = my + dy[d];
                if (nx >= 0 && nx < w && ny >= 0 && ny < h) {
                    counts[ny * w + nx]++;
                }
            }
        }

        entries[count].w = w;
        entries[count].h = h;
        entries[count].n_mines = m;
        entries[count].start_tile = sy * w + sx;
        entries[count].mines = mines;
        entries[count].counts = counts;
        count++;
    }

    free(line);
    fclose(f);
    *out_count = count;
    return entries;
}

static double now_sec(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (double)ts.tv_sec + (double)ts.tv_nsec * 1e-9;
}

int main(int argc, char **argv) {
    const char *corpus_path = argc > 1 ? argv[1] : "../../corpus/expert_easy.txt";

    size_t count = 0;
    CorpusEntry *entries = load_corpus(corpus_path, &count);
    if (count == 0) {
        fprintf(stderr, "Corpus is empty: %s\n", corpus_path);
        return 1;
    }

    struct grid_info gi;
    int cached_w = entries[0].w;
    int cached_h = entries[0].h;
    init_square_grid_info(&gi, cached_w, cached_h);

    signed char *solvegrid = (signed char *)malloc((size_t)(cached_w * cached_h));
    if (!solvegrid) {
        fprintf(stderr, "OOM\n");
        return 1;
    }

    /* Warmup */
    size_t warmup = count < 500 ? count : 500;
    for (size_t i = 0; i < warmup; i++) {
        CorpusEntry *e = &entries[i];
        if (e->w != cached_w || e->h != cached_h) {
            free(gi.neighbours);
            free(solvegrid);
            cached_w = e->w;
            cached_h = e->h;
            init_square_grid_info(&gi, cached_w, cached_h);
            solvegrid = (signed char *)malloc((size_t)(cached_w * cached_h));
        }
        memset(solvegrid, -2, (size_t)gi.ntiles);
        solvegrid[e->start_tile] = corpus_open(e, e->start_tile);
        minesolve(&gi, e->w, e->h, e->n_mines, solvegrid, corpus_open, NULL, e, NULL);
    }

    /* Timed batch */
    size_t won = 0;
    double won_sec = 0.0;
    double t0 = now_sec();
    for (size_t i = 0; i < count; i++) {
        CorpusEntry *e = &entries[i];
        if (e->w != cached_w || e->h != cached_h) {
            free(gi.neighbours);
            free(solvegrid);
            cached_w = e->w;
            cached_h = e->h;
            init_square_grid_info(&gi, cached_w, cached_h);
            solvegrid = (signed char *)malloc((size_t)(cached_w * cached_h));
        }
        memset(solvegrid, -2, (size_t)gi.ntiles);
        solvegrid[e->start_tile] = corpus_open(e, e->start_tile);
        double bt0 = now_sec();
        int ret = minesolve(&gi, e->w, e->h, e->n_mines, solvegrid, corpus_open, NULL, e, NULL);
        if (ret == 0) {
            won_sec += now_sec() - bt0;
            won++;
        }
    }
    double elapsed = now_sec() - t0;
    double us_per_board = (elapsed * 1e6) / (double)count;
    double us_per_won = won > 0 ? (won_sec * 1e6) / (double)won : 0.0;

    if (elapsed < 1.0) {
        printf("[c-mines] %zu boards (%zu won) in %.2fms (%.2f us/board, %.2f us/won)\n",
               count, won, elapsed * 1e3, us_per_board, us_per_won);
    } else {
        printf("[c-mines] %zu boards (%zu won) in %.2fs (%.2f us/board, %.2f us/won)\n",
               count, won, elapsed, us_per_board, us_per_won);
    }

    free(solvegrid);
    free(gi.neighbours);
    for (size_t i = 0; i < count; i++) {
        free(entries[i].mines);
        free(entries[i].counts);
    }
    free(entries);
    return 0;
}
