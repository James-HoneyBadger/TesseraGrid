/* SPDX-License-Identifier: MIT */
/* Native Win32/GDI shell, intended for Handheld PC Windows CE 2.0. */
#include <windows.h>
#include "life.h"

#define BAR 24
#define STATUS 20
#define BUTTONS 6
#define TICK 1
static Life grid;
static int running, cursor_x, cursor_y;
static int speed = 250;
static HBRUSH dead_brush, live_brush;

static int tile(RECT r)
{
    int x = (r.right-r.left) / LIFE_WIDTH;
    int y = (r.bottom-r.top-BAR-STATUS) / LIFE_HEIGHT;
    int t = x < y ? x : y;
    return t > 0 ? t : 0;
}
static RECT board(RECT client)
{
    RECT r;
    int t = tile(client);
    r.left = (client.right-LIFE_WIDTH*t)/2;
    r.top = BAR+(client.bottom-BAR-STATUS-LIFE_HEIGHT*t)/2;
    r.right = r.left+LIFE_WIDTH*t;
    r.bottom = r.top+LIFE_HEIGHT*t;
    return r;
}
static void pause_game(HWND w)
{
    KillTimer(w, TICK);
    running = 0;
}
static void toggle_run(HWND w)
{
    if (running) pause_game(w);
    else running = SetTimer(w, TICK, speed, NULL) != 0;
}
static void action(HWND w, int n)
{
    switch (n) {
    case 0: toggle_run(w); break;
    case 1: pause_game(w); life_step(&grid); break;
    case 2: pause_game(w); life_clear(&grid); break;
    case 3: pause_game(w); life_random(&grid, (unsigned)GetTickCount()); break;
    case 4: pause_game(w); life_glider(&grid, cursor_x, cursor_y); break;
    case 5: grid.wrap = !grid.wrap; break;
    }
    InvalidateRect(w, NULL, FALSE);
}
static void paint(HWND w)
{
    PAINTSTRUCT ps;
    HDC dc = BeginPaint(w, &ps);
    RECT c, b, r;
    int t, x, y, start, i;
    WCHAR status[100];
    LPCWSTR names[BUTTONS];
    GetClientRect(w, &c);
    b = board(c);
    t = tile(c);
    names[0] = running ? L"Pause" : L"Run";
    names[1] = L"Step"; names[2] = L"Clear"; names[3] = L"Random";
    names[4] = L"Glider"; names[5] = grid.wrap ? L"Wrap: on" : L"Wrap: off";
    FillRect(dc, &c, (HBRUSH)GetStockObject(WHITE_BRUSH));
    SetBkMode(dc, TRANSPARENT);
    SetTextColor(dc, RGB(0,0,0));
    for (i=0; i<BUTTONS; ++i) {
        r.left=i*c.right/BUTTONS; r.right=(i+1)*c.right/BUTTONS;
        r.top=0; r.bottom=BAR;
        FrameRect(dc, &r, (HBRUSH)GetStockObject(BLACK_BRUSH));
        DrawText(dc, names[i], -1, &r, DT_CENTER|DT_VCENTER|DT_SINGLELINE);
    }
    if (t > 0) {
        FillRect(dc, &b, dead_brush);
        /* Draw horizontal runs instead of one GDI call per live cell. */
        for (y=0; y<LIFE_HEIGHT; ++y) {
            x=0;
            while (x<LIFE_WIDTH) {
                if (!life_get(&grid,x,y)) { ++x; continue; }
                start=x++;
                while (x<LIFE_WIDTH && life_get(&grid,x,y)) ++x;
                r.left=b.left+start*t; r.right=b.left+x*t;
                r.top=b.top+y*t; r.bottom=r.top+t;
                FillRect(dc, &r, live_brush);
            }
        }
        if (!running) {
            r.left=b.left+cursor_x*t; r.right=r.left+t;
            r.top=b.top+cursor_y*t; r.bottom=r.top+t;
            FrameRect(dc,&r,(HBRUSH)GetStockObject(WHITE_BRUSH));
        }
    }
    wsprintf(status,L"Gen %lu   Live %u   %d ms   Space: run  Enter: edit  +/-: speed",
             grid.generation,grid.population,speed);
    r=c; r.top=c.bottom-STATUS;
    DrawText(dc,status,-1,&r,DT_LEFT|DT_VCENTER|DT_SINGLELINE);
    EndPaint(w,&ps);
}
static LRESULT CALLBACK window_proc(HWND w, UINT msg, WPARAM wp, LPARAM lp)
{
    RECT c,b;
    int x,y,t,n;
    switch (msg) {
    case WM_PAINT: paint(w); return 0;
    case WM_SIZE: InvalidateRect(w,NULL,FALSE); return 0;
    case WM_TIMER:
        if (wp==TICK && running) {life_step(&grid); InvalidateRect(w,NULL,FALSE);}
        return 0;
    case WM_LBUTTONDOWN:
        x=(short)LOWORD(lp); y=(short)HIWORD(lp);
        GetClientRect(w,&c);
        if (y>=0 && y<BAR && x>=0 && x<c.right && c.right>0) {
            n=x*BUTTONS/c.right;
            action(w,n);
        } else {
            b=board(c); t=tile(c);
            if (t>0 && x>=b.left && x<b.right && y>=b.top && y<b.bottom) {
                pause_game(w);
                cursor_x=(x-b.left)/t; cursor_y=(y-b.top)/t;
                life_set(&grid,cursor_x,cursor_y,!life_get(&grid,cursor_x,cursor_y));
                InvalidateRect(w,NULL,FALSE);
            }
        }
        return 0;
    case WM_KEYDOWN:
        switch (wp) {
        case VK_SPACE: action(w,0); return 0;
        case 'S': action(w,1); return 0;
        case 'C': action(w,2); return 0;
        case 'R': action(w,3); return 0;
        case 'G': action(w,4); return 0;
        case 'W': action(w,5); return 0;
        case VK_LEFT: if (cursor_x>0) --cursor_x; break;
        case VK_RIGHT: if (cursor_x<LIFE_WIDTH-1) ++cursor_x; break;
        case VK_UP: if (cursor_y>0) --cursor_y; break;
        case VK_DOWN: if (cursor_y<LIFE_HEIGHT-1) ++cursor_y; break;
        case VK_RETURN: pause_game(w);
            life_set(&grid,cursor_x,cursor_y,!life_get(&grid,cursor_x,cursor_y)); break;
        case VK_ESCAPE: pause_game(w); break;
        default: return DefWindowProc(w,msg,wp,lp);
        }
        InvalidateRect(w,NULL,FALSE); return 0;
    case WM_CHAR:
        if (wp=='+' || wp=='=') {if (speed>125) speed-=125;}
        else if (wp=='-') {if (speed<2000) speed+=125;}
        else return 0;
        if (running) {pause_game(w); toggle_run(w);}
        InvalidateRect(w,NULL,FALSE); return 0;
    case WM_DESTROY: pause_game(w); PostQuitMessage(0); return 0;
    }
    return DefWindowProc(w,msg,wp,lp);
}
int WINAPI WinMain(HINSTANCE inst,HINSTANCE prev,LPWSTR cmd,int show)
{
    WNDCLASS wc;
    HWND w;
    MSG msg;
    int result;
    (void)prev; (void)cmd; (void)show;
    ZeroMemory(&wc,sizeof(wc));
    wc.lpfnWndProc=window_proc; wc.hInstance=inst; wc.lpszClassName=L"TesseraGridCE";
    if (!RegisterClass(&wc)) return 1;
    dead_brush=CreateSolidBrush(RGB(0,0,0));
    live_brush=CreateSolidBrush(RGB(0,192,64));
    if (!dead_brush || !live_brush) {
        if (dead_brush) DeleteObject(dead_brush);
        if (live_brush) DeleteObject(live_brush);
        return 1;
    }
    life_clear(&grid); cursor_x=LIFE_WIDTH/2; cursor_y=LIFE_HEIGHT/2;
    life_glider(&grid,cursor_x,cursor_y);
    w=CreateWindow(wc.lpszClassName,L"TesseraGrid CE",WS_OVERLAPPED|WS_CAPTION|WS_SYSMENU,
        CW_USEDEFAULT,CW_USEDEFAULT,CW_USEDEFAULT,CW_USEDEFAULT,NULL,NULL,inst,NULL);
    if (!w) {DeleteObject(dead_brush); DeleteObject(live_brush); return 1;}
    ShowWindow(w,SW_SHOWMAXIMIZED); UpdateWindow(w);
    while ((result=GetMessage(&msg,NULL,0,0))>0) {
        TranslateMessage(&msg); DispatchMessage(&msg);
    }
    DeleteObject(dead_brush); DeleteObject(live_brush);
    return result<0 ? 1 : (int)msg.wParam;
}
