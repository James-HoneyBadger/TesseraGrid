/* SPDX-License-Identifier: MIT */
#define WIN32_LEAN_AND_MEAN
#define WINVER 0x0400
#define _WIN32_WINNT 0x0400
#include "analysis.h"
#include "classic.h"
#include "history.h"
#include <windows.h>
#include <commdlg.h>
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
enum {
    TG_ID_RUN = 100,
    TG_ID_STEP,
    TG_ID_RANDOM,
    TG_ID_CLEAR,
    TG_ID_APPLY,
    TG_ID_PATTERN,
    TG_ID_UNDO,
    TG_ID_OPEN,
    TG_ID_SAVE,
    TG_ID_CSV,
    TG_ID_QUIT,
    TG_ID_ABOUT,
    TG_ID_THEME,
    TG_ID_RUN_N,
    TG_ID_REDO,
    TG_ID_ANALYSIS,
    TG_ID_WORKERS,
    TG_ID_BRUSH
};
enum {
    TG_ID_MODE = 200,
    TG_ID_WIDTH,
    TG_ID_HEIGHT,
    TG_ID_BOUNDARY,
    TG_ID_RULE,
    TG_ID_STATES,
    TG_ID_WOLFRAM,
    TG_ID_SEED,
    TG_ID_DENSITY,
    TG_ID_SPEED,
    TG_ID_PATTERNS,
    TG_ID_STEPS
};
static Grid g;
static History history;
static Cycle cycle;
static unsigned workers = 1, brush_size = 1;
static int tracking_cycle;
static int running, painting, brush, lastx = -1, lasty = -1, theme;
static HWND mainwin, inputs[12], labels[12], buttons[7], stats;
static RECT board;
static unsigned long pixels[MAX_CELLS];
static const char *field_names[] = {"Automaton",   "Grid width",   "Grid height",  "Boundary",
                                    "B/S rule",    "Decay states", "Wolfram rule", "Random seed",
                                    "Density (%)", "Delay (ms)",   "Pattern",      "Run N steps"};
static const char *button_names[] = {"Run / Pause",    "Step",         "Randomize", "Clear",
                                     "Apply settings", "Load pattern", "Undo"};
static const unsigned long palette[16] = {
    0x101c20, 0x60e870, 0xffdf60, 0xf05060, 0x58baff, 0xc080ff, 0xffa040, 0x456070,
    0x3c5666, 0x344d5a, 0x2d4550, 0x263e47, 0x20363e, 0x1b3036, 0x182a30, 0x14242a};
static const char *pattern_names[] = {"Glider", "Blinker", "Block", "Ten-cell line", "Wire clock"};
static void pause_sim(void) {
    if (running)
        history_push(&history, &g);
    running = 0;
    KillTimer(mainwin, 1);
}
static void snapshot(void) { history_push(&history, &g); }
static void advance(void) {
    if (!tracking_cycle) {
        cycle_begin(&cycle, &g);
        tracking_cycle = 1;
    }
    step_workers(&g, workers);
    cycle_observe(&cycle, &g);
}
static void number(HWND c, unsigned long n) {
    char s[32];
    sprintf(s, "%lu", n);
    SetWindowText(c, s);
}
static int read_number(HWND c, unsigned long lo, unsigned long hi, unsigned long *n) {
    char s[32], *e;
    unsigned long v;
    GetWindowText(c, s, sizeof(s));
    if (s[0] < '0' || s[0] > '9')
        return 0;
    v = strtoul(s, &e, 10);
    if (*e || v < lo || v > hi)
        return 0;
    *n = v;
    return 1;
}
static void sync_controls(void) {
    char s[32];
    int i, k = 0;
    SendMessage(inputs[0], CB_SETCURSEL, g.mode, 0);
    number(inputs[1], g.w);
    number(inputs[2], g.h);
    SendMessage(inputs[3], CB_SETCURSEL, g.boundary, 0);
    s[k++] = 'B';
    for (i = 0; i <= 8; i++)
        if (g.birth & (1U << i))
            s[k++] = (char)('0' + i);
    s[k++] = '/';
    s[k++] = 'S';
    for (i = 0; i <= 8; i++)
        if (g.survive & (1U << i))
            s[k++] = (char)('0' + i);
    s[k] = 0;
    SetWindowText(inputs[4], s);
    number(inputs[5], g.states);
    number(inputs[6], g.rule);
    number(inputs[7], g.seed);
}
static void refresh(void) {
    char s[256], period[40];
    double p;
    Metrics m;
    unsigned long size = (unsigned long)g.w * g.h;
    p = (double)g.pop / size;
    measure(&g, &m);
    if (tracking_cycle && cycle.period)
        sprintf(period, " | Period %lu", cycle.period);
    else
        period[0] = 0;
    sprintf(s, "%s | Gen %lu | Nonzero %lu (%.2f%%) | State entropy %.3f | %s", mode_names[g.mode],
            g.gen, g.pop, 100 * p, m.entropy, running ? "Running" : "Paused");
    strcat(s, period);
    SetWindowText(stats, s);
    InvalidateRect(mainwin, &board, FALSE);
}
static void layout(void) {
    RECT r;
    int i, w, h, x, y;
    GetClientRect(mainwin, &r);
    w = r.right - 205;
    h = r.bottom - 30;
    if (w < 1)
        w = 1;
    if (h < 1)
        h = 1;
    if ((long)w * g.h > (long)h * g.w)
        w = (int)((long)h * g.w / g.h);
    else
        h = (int)((long)w * g.h / g.w);
    if (w < 1)
        w = 1;
    if (h < 1)
        h = 1;
    board.left = 200 + (r.right - 200 - w) / 2;
    board.top = (r.bottom - 24 - h) / 2;
    board.right = board.left + w;
    board.bottom = board.top + h;
    for (i = 0; i < 12; i++) {
        y = 8 + i * 23;
        MoveWindow(labels[i], 6, y + 3, 83, 20, TRUE);
        MoveWindow(inputs[i], 89, y, 106, (i == 0 || i == 3 || i == 10) ? 180 : 21, TRUE);
    }
    for (i = 0; i < 7; i++) {
        x = 6 + (i % 2) * 95;
        y = 288 + (i / 2) * 27;
        MoveWindow(buttons[i], x, y, 91, 25, TRUE);
    }
    MoveWindow(stats, 5, r.bottom - 23, r.right - 10, 22, TRUE);
    InvalidateRect(mainwin, 0, TRUE);
}
static void error(const char *s) {
    MessageBox(mainwin, s, "TesseraGrid Classic", MB_OK | MB_ICONEXCLAMATION);
}
static int apply(void) {
    unsigned long w, h, st, rule, seed, den, delay, n;
    unsigned b, v;
    int m, bd;
    char s[32];
    m = (int)SendMessage(inputs[0], CB_GETCURSEL, 0, 0);
    bd = (int)SendMessage(inputs[3], CB_GETCURSEL, 0, 0);
    GetWindowText(inputs[4], s, sizeof(s));
    if (m < 0 || m >= MODES || bd < 0 || bd > 2 || !parse_rule(s, &b, &v) ||
        !read_number(inputs[1], 16, 512, &w) || !read_number(inputs[2], 16, 512, &h) ||
        !read_number(inputs[5], 3, 16, &st) || !read_number(inputs[6], 0, 255, &rule) ||
        !read_number(inputs[7], 0, 0xffffffffUL, &seed) || !read_number(inputs[8], 0, 100, &den) ||
        !read_number(inputs[9], 10, 5000, &delay) || !read_number(inputs[11], 1, 10000, &n)) {
        error("Invalid settings. Grid 16-512; B/S counts 0-8; states 3-16; rule "
              "0-255; density "
              "0-100; delay 10-5000; steps 1-10000.");
        return 0;
    }
    pause_sim();
    if (g.w != w || g.h != h || g.mode != (unsigned)m || g.states != st)
        reset(&g, m, w, h);
    tracking_cycle = 0;
    g.birth = b;
    g.survive = v;
    g.states = st;
    g.rule = rule;
    g.boundary = bd;
    g.seed = seed;
    sync_controls();
    layout();
    snapshot();
    refresh();
    return 1;
}
static int choose_file(char *path, const char *filter, const char *ext, int save) {
    OPENFILENAME ofn;
    memset(&ofn, 0, sizeof(ofn));
    path[0] = 0;
    ofn.lStructSize = sizeof(ofn);
    ofn.hwndOwner = mainwin;
    ofn.lpstrFilter = filter;
    ofn.lpstrFile = path;
    ofn.nMaxFile = MAX_PATH;
    ofn.lpstrDefExt = ext;
    ofn.Flags =
        OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR | (save ? OFN_OVERWRITEPROMPT : OFN_FILEMUSTEXIST);
    return save ? GetSaveFileName(&ofn) : GetOpenFileName(&ofn);
}
static void action(int id) {
    char path[MAX_PATH];
    unsigned long n, d, i;
    FILE *f;
    switch (id) {
    case TG_ID_RUN:
        if (running)
            pause_sim();
        else {
            if (!read_number(inputs[9], 10, 5000, &n)) {
                error("Delay must be 10-5000 ms.");
                return;
            }
            running = SetTimer(mainwin, 1, (UINT)n, 0) != 0;
        }
        break;
    case TG_ID_STEP:
        pause_sim();
        advance();
        break;
    case TG_ID_RUN_N:
        if (!read_number(inputs[11], 1, 10000, &n)) {
            error("Steps must be 1-10000.");
            return;
        }
        if (n * (double)g.w * g.h > 25000000.0) {
            error("Batch limited to 25 million cell updates. Use fewer steps.");
            return;
        }
        pause_sim();
        for (i = 0; i < n; i++)
            advance();
        break;
    case TG_ID_RANDOM:
        if (!read_number(inputs[7], 0, 0xffffffffUL, &n) || !read_number(inputs[8], 0, 100, &d)) {
            error("Invalid seed or density.");
            return;
        }
        pause_sim();
        tracking_cycle = 0;
        randomize(&g, n, (unsigned)d);
        break;
    case TG_ID_CLEAR:
        pause_sim();
        tracking_cycle = 0;
        clear(&g);
        break;
    case TG_ID_APPLY:
        apply();
        return;
    case TG_ID_PATTERN:
        pause_sim();
        tracking_cycle = 0;
        pattern(&g, (unsigned)SendMessage(inputs[10], CB_GETCURSEL, 0, 0));
        sync_controls();
        break;
    case TG_ID_UNDO:
    case TG_ID_REDO:
        pause_sim();
        tracking_cycle = 0;
        if (history_move(&history, &g, id == TG_ID_UNDO ? -1 : 1)) {
            sync_controls();
            layout();
        }
        refresh();
        return;
    case TG_ID_ANALYSIS: {
        Metrics m;
        char text[512];
        pause_sim();
        measure(&g, &m);
        if (m.population)
            sprintf(text,
                    "Population: %lu\nState entropy: %.6f bits/cell\nBounds: (%u,%u) "
                    "to (%u,%u)",
                    m.population, m.entropy, m.min_x, m.min_y, m.max_x, m.max_y);
        else
            sprintf(text, "Empty grid\nState entropy: %.6f", m.entropy);
        MessageBox(mainwin, text, "Grid analysis", MB_OK);
        return;
    }
    case TG_ID_OPEN:
        pause_sim();
        if (choose_file(path, "Classic session (*.tgc)\0*.tgc\0All files\0*.*\0", "tgc", 0)) {
            if (!load_grid(&g, path)) {
                error("Invalid or unreadable Classic session.");
            } else {
                tracking_cycle = 0;
                sync_controls();
                layout();
                snapshot();
            }
        }
        break;
    case TG_ID_SAVE:
        pause_sim();
        if (choose_file(path, "Classic session (*.tgc)\0*.tgc\0", "tgc", 1) && !save_grid(&g, path))
            error("Could not save session.");
        break;
    case TG_ID_CSV:
        pause_sim();
        if (choose_file(path, "CSV files (*.csv)\0*.csv\0", "csv", 1)) {
            f = fopen(path, "w");
            if (!f)
                error("Could not create CSV.");
            else {
                int ok =
                    fprintf(f,
                            "mode,width,height,generation,nonzero,density,seed,"
                            "birth_mask,survival_"
                            "mask,boundary,states,wolfram\n%s,%u,%u,%lu,%lu,%.8f,%"
                            "lu,%u,%u,%u,%u,%u\n",
                            mode_names[g.mode], g.w, g.h, g.gen, g.pop, (double)g.pop / (g.w * g.h),
                            g.seed, g.birth, g.survive, g.boundary, g.states, g.rule) > 0;
                if (fclose(f) != 0)
                    ok = 0;
                if (!ok)
                    error("CSV write failed.");
            }
        }
        break;
    case TG_ID_WORKERS:
        workers = 3 - workers;
        CheckMenuItem(GetSubMenu(GetMenu(mainwin), 1), TG_ID_WORKERS,
                      MF_BYCOMMAND | (workers == 2 ? MF_CHECKED : MF_UNCHECKED));
        break;
    case TG_ID_BRUSH:
        brush_size = brush_size == 1 ? 3 : brush_size == 3 ? 5 : 1;
        {
            char label[48];
            sprintf(label, "Brush size: %u (cycle)", brush_size);
            ModifyMenu(GetSubMenu(GetMenu(mainwin), 2), TG_ID_BRUSH, MF_BYCOMMAND | MF_STRING,
                       TG_ID_BRUSH, label);
            DrawMenuBar(mainwin);
        }
        break;
    case TG_ID_THEME:
        theme = !theme;
        break;
    case TG_ID_ABOUT:
        MessageBox(mainwin,
                   "TesseraGrid 2000 0.4\nHoney Badger Universe LLC\nMIT "
                   "license\n\nEleven automata. "
                   "Native Windows 2000.\nApply settings before changing modes or "
                   "rules.\nClick and drag "
                   "to paint. Space runs, F2 steps.\nAnt and hex modes always "
                   "wrap.\nElementary rules "
                   "evolve the current row.\nSession files are Classic-specific.",
                   "About", MB_OK | MB_ICONINFORMATION);
        return;
    case TG_ID_QUIT:
        DestroyWindow(mainwin);
        return;
    }
    if (id == TG_ID_STEP || id == TG_ID_RUN_N || id == TG_ID_RANDOM || id == TG_ID_CLEAR ||
        id == TG_ID_PATTERN)
        snapshot();
    refresh();
    SetFocus(mainwin);
}
static void paint(HWND w) {
    PAINTSTRUCT ps;
    BITMAPINFO bi;
    HDC dc;
    unsigned long i, n = (unsigned long)g.w * g.h;
    unsigned v;
    dc = BeginPaint(w, &ps);
    memset(&bi, 0, sizeof(bi));
    bi.bmiHeader.biSize = sizeof(BITMAPINFOHEADER);
    bi.bmiHeader.biWidth = g.w;
    bi.bmiHeader.biHeight = -(long)g.h;
    bi.bmiHeader.biPlanes = 1;
    bi.bmiHeader.biBitCount = 32;
    bi.bmiHeader.biCompression = BI_RGB;
    for (i = 0; i < n; i++) {
        v = g.cells[i];
        pixels[i] = theme ? (v ? 0x101010 : 0xe8e8e8) : palette[v];
    }
    if (g.mode == ANT)
        pixels[g.ay * g.w + g.ax] = 0x58baff;
    SetStretchBltMode(dc, COLORONCOLOR);
    StretchDIBits(dc, board.left, board.top, board.right - board.left, board.bottom - board.top, 0,
                  0, g.w, g.h, pixels, &bi, DIB_RGB_COLORS, SRCCOPY);
    EndPaint(w, &ps);
}
static int hit(LPARAM lp, int *x, int *y) {
    int px = (short)LOWORD(lp), py = (short)HIWORD(lp);
    if (px < board.left || px >= board.right || py < board.top || py >= board.bottom)
        return 0;
    *x = (int)((long)(px - board.left) * g.w / (board.right - board.left));
    *y = (int)((long)(py - board.top) * g.h / (board.bottom - board.top));
    return 1;
}
static void mark(int x, int y) {
    int dx, dy, r = (int)brush_size / 2;
    for (dy = -r; dy <= r; ++dy)
        for (dx = -r; dx <= r; ++dx)
            if (x + dx >= 0 && x + dx < (int)g.w && y + dy >= 0 && y + dy < (int)g.h)
                g.cells[(y + dy) * g.w + x + dx] = (unsigned char)brush;
    tracking_cycle = 0;
    if (g.mode == ELEMENTARY)
        g.row = y;
}
static void stroke(int x, int y) {
    int dx = abs(x - lastx), dy = -abs(y - lasty);
    int sx = lastx < x ? 1 : -1, sy = lasty < y ? 1 : -1;
    int err = dx + dy, e, px = lastx, py = lasty;
    for (;;) {
        mark(px, py);
        if (px == x && py == y)
            break;
        e = 2 * err;
        if (e >= dy) {
            err += dy;
            px += sx;
        }
        if (e <= dx) {
            err += dx;
            py += sy;
        }
    }
    lastx = x;
    lasty = y;
    recount(&g);
    refresh();
}
static HWND control(const char *cls, const char *name, DWORD style, int id, HINSTANCE inst) {
    HWND c = CreateWindow(cls, name, WS_CHILD | WS_VISIBLE | style, 0, 0, 0, 0, mainwin, (HMENU)id,
                          inst, 0);
    if (c)
        SendMessage(c, WM_SETFONT, (WPARAM)GetStockObject(DEFAULT_GUI_FONT), TRUE);
    return c;
}
static void menus(HWND w) {
    HMENU m = CreateMenu(), f = CreatePopupMenu(), s = CreatePopupMenu(), v = CreatePopupMenu();
    AppendMenu(f, MF_STRING, TG_ID_OPEN, "&Open session...");
    AppendMenu(f, MF_STRING, TG_ID_SAVE, "&Save session...");
    AppendMenu(f, MF_STRING, TG_ID_CSV, "Export &CSV summary...");
    AppendMenu(f, MF_SEPARATOR, 0, 0);
    AppendMenu(f, MF_STRING, TG_ID_QUIT, "E&xit");
    AppendMenu(s, MF_STRING, TG_ID_RUN, "&Run / Pause\tSpace");
    AppendMenu(s, MF_STRING, TG_ID_STEP, "&Step\tF2");
    AppendMenu(s, MF_STRING, TG_ID_RUN_N, "Run &N steps");
    AppendMenu(s, MF_STRING, TG_ID_UNDO, "&Undo");
    AppendMenu(s, MF_STRING, TG_ID_REDO, "&Redo");
    AppendMenu(s, MF_STRING, TG_ID_ANALYSIS, "Grid &analysis...");
    AppendMenu(s, MF_STRING, TG_ID_RANDOM, "Randomize");
    AppendMenu(s, MF_STRING, TG_ID_CLEAR, "Clear");
    AppendMenu(v, MF_STRING, TG_ID_THEME, "Toggle monochrome");
    AppendMenu(v, MF_STRING, TG_ID_BRUSH, "Brush size: 1 (cycle)");
    AppendMenu(s, MF_STRING, TG_ID_WORKERS, "Two worker threads (large grids)");
    AppendMenu(m, MF_POPUP, (UINT)f, "&File");
    AppendMenu(m, MF_POPUP, (UINT)s, "&Simulation");
    AppendMenu(m, MF_POPUP, (UINT)v, "&View");
    AppendMenu(m, MF_STRING, TG_ID_ABOUT, "&About");
    SetMenu(w, m);
}
static LRESULT CALLBACK proc(HWND w, UINT msg, WPARAM wp, LPARAM lp) {
    HINSTANCE inst;
    int i, j, x, y;
    switch (msg) {
    case WM_CREATE:
        mainwin = w;
        inst = ((CREATESTRUCT *)lp)->hInstance;
        for (i = 0; i < 12; i++) {
            labels[i] = control("STATIC", field_names[i], SS_LEFT, 0, inst);
            inputs[i] =
                control(i == 0 || i == 3 || i == 10 ? "COMBOBOX" : "EDIT", "",
                        i == 0 || i == 3 || i == 10 ? CBS_DROPDOWNLIST | WS_VSCROLL | WS_TABSTOP
                                                    : WS_BORDER | ES_AUTOHSCROLL | WS_TABSTOP,
                        TG_ID_MODE + i, inst);
            if (!labels[i] || !inputs[i])
                return -1;
        }
        for (i = 0; i < 7; i++) {
            buttons[i] =
                control("BUTTON", button_names[i], BS_PUSHBUTTON | WS_TABSTOP, TG_ID_RUN + i, inst);
            if (!buttons[i])
                return -1;
        }
        stats = control("STATIC", "", SS_SUNKEN, 0, inst);
        if (!stats)
            return -1;
        for (i = 0; i < MODES; i++)
            SendMessage(inputs[0], CB_ADDSTRING, 0, (LPARAM)mode_names[i]);
        SendMessage(inputs[3], CB_ADDSTRING, 0, (LPARAM) "Wrap");
        SendMessage(inputs[3], CB_ADDSTRING, 0, (LPARAM) "Fixed dead");
        SendMessage(inputs[3], CB_ADDSTRING, 0, (LPARAM) "Reflect");
        for (j = 0; j < 5; j++)
            SendMessage(inputs[10], CB_ADDSTRING, 0, (LPARAM)pattern_names[j]);
        SendMessage(inputs[10], CB_SETCURSEL, 0, 0);
        number(inputs[8], 25);
        number(inputs[9], 100);
        number(inputs[11], 100);
        reset(&g, LIFE, 128, 96);
        tracking_cycle = 0;
        pattern(&g, 0);
        snapshot();
        sync_controls();
        menus(w);
        layout();
        refresh();
        return 0;
    case WM_GETMINMAXINFO:
        ((MINMAXINFO *)lp)->ptMinTrackSize.x = 620;
        ((MINMAXINFO *)lp)->ptMinTrackSize.y = 470;
        return 0;
    case WM_SIZE:
        if (wp != SIZE_MINIMIZED && stats)
            layout();
        return 0;
    case WM_PAINT:
        paint(w);
        return 0;
    case WM_COMMAND:
        i = LOWORD(wp);
        if (i >= TG_ID_RUN && i <= TG_ID_BRUSH) {
            action(i);
            return 0;
        }
        break;
    case WM_TIMER:
        if (wp == 1 && running) {
            advance();
            refresh();
        }
        return 0;
    case WM_LBUTTONDOWN:
        if (hit(lp, &x, &y)) {
            SetFocus(w);
            pause_sim();
            painting = 1;
            SetCapture(w);
            brush = (g.cells[y * g.w + x] + 1) % (maxstate(&g) + 1);
            lastx = x;
            lasty = y;
            stroke(x, y);
        }
        return 0;
    case WM_MOUSEMOVE:
        if (painting && hit(lp, &x, &y) && (x != lastx || y != lasty)) {
            stroke(x, y);
        }
        return 0;
    case WM_LBUTTONUP:
        if (painting) {
            painting = 0;
            snapshot();
            ReleaseCapture();
        }
        return 0;
    case WM_CAPTURECHANGED:
        if (painting)
            snapshot();
        painting = 0;
        return 0;
    case WM_KEYDOWN:
        if (wp == VK_SPACE)
            action(TG_ID_RUN);
        else if (wp == VK_F2)
            action(TG_ID_STEP);
        else
            break;
        return 0;
    case WM_DESTROY:
        pause_sim();
        history_clear(&history);
        PostQuitMessage(0);
        return 0;
    }
    return DefWindowProc(w, msg, wp, lp);
}
int WINAPI WinMain(HINSTANCE inst, HINSTANCE prev, LPSTR cmd, int show) {
    WNDCLASS wc;
    HWND w;
    MSG msg;
    int r;
    (void)prev;
    (void)cmd;
    memset(&wc, 0, sizeof(wc));
    wc.lpfnWndProc = proc;
    wc.hInstance = inst;
    wc.lpszClassName = "TesseraClassic";
    wc.hbrBackground = (HBRUSH)(COLOR_BTNFACE + 1);
    wc.hCursor = LoadCursor(0, IDC_ARROW);
    wc.hIcon = LoadIcon(0, IDI_APPLICATION);
    if (!RegisterClass(&wc))
        return 1;
    w = CreateWindow(wc.lpszClassName, "TesseraGrid 2000 - Cellular Automata Laboratory",
                     WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN, CW_USEDEFAULT, CW_USEDEFAULT, 780, 540,
                     0, 0, inst, 0);
    if (!w)
        return 1;
    ShowWindow(w, show);
    UpdateWindow(w);
    SetFocus(w);
    while ((r = GetMessage(&msg, 0, 0, 0)) > 0) {
        TranslateMessage(&msg);
        DispatchMessage(&msg);
    }
    return r < 0 ? 1 : (int)msg.wParam;
}
