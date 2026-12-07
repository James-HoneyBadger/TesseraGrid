//! Optional X11 frontend; no external Rust crates.
//! Xlib ABI declarations use native C integer and pointer widths.
use std::{
    ffi::{c_char, c_int, c_long, c_uint, c_ulong, c_void, CString},
    ptr,
    sync::atomic::{AtomicI32, Ordering},
    time::{Duration, Instant},
};
use tesseragrid_hurd::{rle::Pattern, Boundary, Grid, Rule};
type D = *mut c_void;
type W = c_ulong;
type GC = *mut c_void;
#[repr(C)]
struct KeyEvent {
    kind: c_int,
    serial: c_ulong,
    send: c_int,
    display: D,
    window: W,
    root: W,
    subwindow: W,
    time: c_ulong,
    x: c_int,
    y: c_int,
    x_root: c_int,
    y_root: c_int,
    state: c_uint,
    keycode: c_uint,
    same_screen: c_int,
}
#[repr(C)]
struct ButtonEvent {
    kind: c_int,
    serial: c_ulong,
    send: c_int,
    display: D,
    window: W,
    root: W,
    subwindow: W,
    time: c_ulong,
    x: c_int,
    y: c_int,
    x_root: c_int,
    y_root: c_int,
    state: c_uint,
    button: c_uint,
    same_screen: c_int,
}
#[repr(C)]
struct ClientEvent {
    kind: c_int,
    serial: c_ulong,
    send: c_int,
    display: D,
    window: W,
    message_type: W,
    format: c_int,
    data: [c_long; 5],
}
#[repr(C)]
struct ConfigureEvent {
    kind: c_int,
    serial: c_ulong,
    send: c_int,
    display: D,
    event: W,
    window: W,
    x: c_int,
    y: c_int,
    width: c_int,
    height: c_int,
    border_width: c_int,
    above: W,
    override_redirect: c_int,
}
#[repr(C)]
union Event {
    kind: c_int,
    pad: [c_long; 24],
    configure: std::mem::ManuallyDrop<ConfigureEvent>,
    key: std::mem::ManuallyDrop<KeyEvent>,
    button: std::mem::ManuallyDrop<ButtonEvent>,
    client: std::mem::ManuallyDrop<ClientEvent>,
}
#[link(name = "libX11.so.6", kind = "dylib", modifiers = "+verbatim")]
extern "C" {
    fn XOpenDisplay(name: *const c_char) -> D;
    fn XDefaultScreen(d: D) -> c_int;
    fn XRootWindow(d: D, s: c_int) -> W;
    fn XDefaultColormap(d: D, s: c_int) -> W;
    fn XAllocNamedColor(
        d: D,
        m: W,
        name: *const c_char,
        screen: *mut Color,
        exact: *mut Color,
    ) -> c_int;
    fn XCreateSimpleWindow(
        d: D,
        p: W,
        x: c_int,
        y: c_int,
        w: c_uint,
        h: c_uint,
        b: c_uint,
        border: W,
        bg: W,
    ) -> W;
    fn XStoreName(d: D, w: W, name: *const c_char) -> c_int;
    fn XSelectInput(d: D, w: W, mask: c_long) -> c_int;
    fn XMapWindow(d: D, w: W) -> c_int;
    fn XCreateGC(d: D, w: W, mask: c_ulong, values: *mut c_void) -> GC;
    fn XSetForeground(d: D, g: GC, pixel: W) -> c_int;
    fn XFillRectangle(
        d: D,
        w: W,
        g: GC,
        x: c_int,
        y: c_int,
        width: c_uint,
        height: c_uint,
    ) -> c_int;
    fn XDrawString(d: D, w: W, g: GC, x: c_int, y: c_int, s: *const c_char, n: c_int) -> c_int;
    fn XPending(d: D) -> c_int;
    fn XFillRectangles(d: D, w: W, g: GC, rects: *const Rect, n: c_int) -> c_int;
    fn XSetInputFocus(d: D, w: W, revert: c_int, time: W) -> c_int;
    fn XNextEvent(d: D, e: *mut Event) -> c_int;
    fn XLookupKeysym(e: *mut KeyEvent, index: c_int) -> W;
    fn XInternAtom(d: D, name: *const c_char, only: c_int) -> W;
    fn XSetWMProtocols(d: D, w: W, atoms: *mut W, count: c_int) -> c_int;
    fn XFlush(d: D) -> c_int;
    fn XFreeGC(d: D, g: GC) -> c_int;
    fn XDestroyWindow(d: D, w: W) -> c_int;
    fn XCloseDisplay(d: D) -> c_int;
    fn XCreatePixmap(d: D, drawable: W, width: c_uint, height: c_uint, depth: c_uint) -> W;
    fn XFreePixmap(d: D, pixmap: W) -> c_int;
    fn XCopyArea(
        d: D,
        src: W,
        dest: W,
        gc: GC,
        src_x: c_int,
        src_y: c_int,
        width: c_uint,
        height: c_uint,
        dest_x: c_int,
        dest_y: c_int,
    ) -> c_int;
    fn XDefaultDepth(d: D, screen: c_int) -> c_int;
    fn XSetGraphicsExposures(d: D, gc: GC, graphics_exposures: c_int) -> c_int;
    fn XSync(d: D, discard: c_int) -> c_int;
    fn XSetErrorHandler(handler: extern "C" fn(D, *mut c_void) -> c_int) -> *mut c_void;
}
#[repr(C)]
struct Rect {
    x: i16,
    y: i16,
    width: u16,
    height: u16,
}
#[repr(C)]
#[derive(Default)]
struct Color {
    pixel: W,
    red: u16,
    green: u16,
    blue: u16,
    flags: c_char,
    pad: c_char,
}
#[repr(C)]
struct XErrorEvent {
    kind: c_int,
    display: D,
    resourceid: W,
    serial: c_ulong,
    error_code: u8,
    request_code: u8,
    minor_code: u8,
}
static X_ERROR_CODE: AtomicI32 = AtomicI32::new(0);
extern "C" fn record_x_error(_d: D, e: *mut c_void) -> c_int {
    let code = if e.is_null() {
        -1
    } else {
        unsafe { (*(e as *const XErrorEvent)).error_code as i32 }
    };
    X_ERROR_CODE.store(code, Ordering::SeqCst);
    0
}
const WIDTH: u32 = 760;
const HEIGHT: u32 = 560;
const TOP: i32 = 108;

const LEFT: i32 = 18;
fn color(d: D, map: W, s: &str) -> Result<W, String> {
    let name = CString::new(s).map_err(|e| e.to_string())?;
    let (mut a, mut b) = (Color::default(), Color::default());
    if unsafe { XAllocNamedColor(d, map, name.as_ptr(), &mut a, &mut b) } == 0 {
        Err(format!("cannot allocate color {s}"))
    } else {
        Ok(a.pixel)
    }
}
const MAX_BACK_EDGE: u32 = 4096;

struct Back {
    pix: W,
    w: u32,
    h: u32,
}

struct Ui {
    d: D,
    w: W,
    g: GC,
    depth: u32,
    pix_w: u32,
    pix_h: u32,
    back: Option<Back>,
    bg: W,
    ink: W,
    grid: W,
    live: W,
    button: W,
}
impl Ui {
    fn alloc_back(&self, w: u32, h: u32) -> Option<Back> {
        if w > MAX_BACK_EDGE || h > MAX_BACK_EDGE {
            return None;
        }
        X_ERROR_CODE.store(0, Ordering::SeqCst);
        let pix = unsafe { XCreatePixmap(self.d, self.w, w, h, self.depth) };
        unsafe {
            XSync(self.d, 0);
        }
        if pix == 0 || X_ERROR_CODE.load(Ordering::SeqCst) != 0 {
            return None;
        }
        Some(Back { pix, w, h })
    }

    fn resize(&mut self, width: i32, height: i32) {
        let w = width.clamp(1, 32767) as u32;
        let h = height.clamp(1, 32767) as u32;
        if w == self.pix_w && h == self.pix_h {
            return;
        }
        self.pix_w = w;
        self.pix_h = h;
        if let Some(back) = self.back.take() {
            unsafe {
                XFreePixmap(self.d, back.pix);
            }
        }
        self.back = self.alloc_back(w, h);
    }

    fn rect(&self, target: W, c: W, x: i32, y: i32, w: u32, h: u32) {
        unsafe {
            XSetForeground(self.d, self.g, c);
            XFillRectangle(self.d, target, self.g, x, y, w, h);
        }
    }
    fn text(&self, target: W, x: i32, y: i32, s: &str) {
        unsafe {
            XSetForeground(self.d, self.g, self.ink);
            XDrawString(
                self.d,
                target,
                self.g,
                x,
                y,
                s.as_ptr().cast(),
                s.len() as c_int,
            );
        }
    }
    fn draw(&self, a: &App) {
        let (target, tw, th) = match &self.back {
            Some(back) => (back.pix, back.w, back.h),
            None => (self.w, a.width as u32, a.height as u32),
        };
        self.rect(target, self.bg, 0, 0, tw, th);
        self.text(
            target,
            18,
            23,
            "TESSERAGRID / GNU HURD     Honey Badger Universe LLC",
        );
        for (i, label) in [
            if a.running { "Pause" } else { "Play" },
            "Step",
            "Clear",
            "Random",
            "Slower",
            "Faster",
            "Zoom -",
            "Zoom +",
            "Load",
            "Save",
        ]
        .iter()
        .enumerate()
        {
            let x = 18 + 73 * i as i32;
            self.rect(target, self.button, x, 34, 68, 25);
            self.text(target, x + 6, 51, label);
        }
        self.text(
            target,
            18,
            76,
            &format!(
                "{} | {} | {}x{} | gen {} | pop {} | {} ms",
                a.rule,
                a.boundary.name(),
                a.grid.width(),
                a.grid.height(),
                a.grid.generation,
                a.grid.population(),
                a.delay
            ),
        );
        for (i, label) in ["Rule [U]", "Boundary [B]", "Pattern [G]", "Grid [H]"]
            .iter()
            .enumerate()
        {
            let x = 18 + i as i32 * 150;
            self.rect(target, self.button, x, 82, 145, 21);
            self.text(target, x + 5, 97, label);
        }
        self.text(target, 623, 97, PATTERNS[a.pattern].0);
        let z = a.zoom;
        let (cols, rows) = a.visible_cells();
        let mut dead = Vec::new();
        let mut live = Vec::new();
        for y in 0..a.grid.height().min(rows) {
            for x in 0..a.grid.width().min(cols) {
                let r = Rect {
                    x: (LEFT + x as i32 * z) as i16,
                    y: (TOP + y as i32 * z) as i16,
                    width: (z - 1) as u16,
                    height: (z - 1) as u16,
                };
                if a.grid.alive(x, y) {
                    live.push(r)
                } else {
                    dead.push(r)
                }
            }
        }
        for (pixel, rects) in [(self.grid, dead), (self.live, live)] {
            unsafe {
                XSetForeground(self.d, self.g, pixel);
            }
            for chunk in rects.chunks(2048) {
                unsafe {
                    XFillRectangles(self.d, target, self.g, chunk.as_ptr(), chunk.len() as c_int);
                }
            }
        }
        if let Some((x, y)) = a.cursor {
            if x < cols && y < rows && x < a.grid.width() && y < a.grid.height() {
                let px = LEFT + x as i32 * z;
                let py = TOP + y as i32 * z;
                self.rect(target, self.button, px, py, z as u32, 1);
                self.rect(target, self.button, px, py, 1, z as u32);
                self.rect(target, self.button, px + z - 1, py, 1, z as u32);
                self.rect(target, self.button, px, py + z - 1, z as u32, 1);
            }
        }
        self.text(
            target,
            18,
            a.height - 21,
            "Space play | N step | C clear | R random | F/D speed | +/- zoom",
        );
        self.text(target, 18, a.height - 7, &a.status);
        if let Some((action, value)) = &a.dialog {
            let w = (a.width - 36).clamp(1, 680);
            self.rect(target, self.ink, LEFT, 112, w as u32, 88);
            self.rect(target, self.bg, LEFT + 2, 114, (w - 4).max(1) as u32, 84);
            self.text(
                target,
                26,
                132,
                match action {
                    8 => "Open RLE path",
                    9 => "Save RLE path (no overwrite)",
                    _ => "Grid dimensions: WIDTHxHEIGHT (shrinking discards edge cells)",
                },
            );
            self.rect(target, self.grid, 26, 140, (w - 20).max(1) as u32, 24);
            let display: String = value
                .chars()
                .map(|c| if c.is_ascii() { c } else { '?' })
                .collect();
            let tail = display.len().saturating_sub(((w - 28).max(6) / 6) as usize);
            self.text(target, 30, 156, &display[tail..]);
            self.text(target, 26, 184, "Enter: confirm | Escape: cancel | Backspace: edit");
        }
        if let Some(back) = &self.back {
            unsafe {
                XCopyArea(self.d, back.pix, self.w, self.g, 0, 0, back.w, back.h, 0, 0);
            }
        }
        unsafe {
            XFlush(self.d);
        }
    }
}
const RULES: [&str; 6] = [
    "B3/S23",
    "B36/S23",
    "B2/S",
    "B3678/S34678",
    "B3/S12345",
    "B36/S125",
];
const PATTERNS: [(&str, &[(usize, usize)]); 5] = [
    ("Glider", &[(1, 0), (2, 1), (0, 2), (1, 2), (2, 2)]),
    ("Block", &[(0, 0), (1, 0), (0, 1), (1, 1)]),
    ("Blinker", &[(0, 0), (1, 0), (2, 0)]),
    ("Toad", &[(1, 0), (2, 0), (3, 0), (0, 1), (1, 1), (2, 1)]),
    ("R-pentomino", &[(1, 0), (2, 0), (0, 1), (1, 1), (1, 2)]),
];
struct App {
    grid: Grid,
    width: i32,
    height: i32,
    rule: Rule,
    boundary: Boundary,
    running: bool,
    delay: u64,
    zoom: i32,
    seed: u64,
    path: String,
    status: String,
    cursor: Option<(usize, usize)>,
    pattern: usize,
    dialog: Option<(i32, String)>,
}
impl App {
    fn grid_width(&self) -> i32 {
        (self.width - 2 * LEFT).max(0)
    }
    fn grid_height(&self) -> i32 {
        (self.height - TOP - 38).max(0)
    }
    fn visible_cells(&self) -> (usize, usize) {
        (
            (self.grid_width() / self.zoom) as usize,
            (self.grid_height() / self.zoom) as usize,
        )
    }
    fn clamp_cursor(&mut self) {
        let (cols, rows) = self.visible_cells();
        self.cursor = match (
            self.cursor,
            cols.min(self.grid.width()),
            rows.min(self.grid.height()),
        ) {
            (Some((x, y)), c, r) if c > 0 && r > 0 => Some((x.min(c - 1), y.min(r - 1))),
            _ => None,
        };
    }
    fn begin_action(&mut self, action: i32) {
        if matches!(action, 8 | 9 | 13) {
            self.running = false;
            self.dialog = Some((
                action,
                if action == 13 {
                    format!("{}x{}", self.grid.width(), self.grid.height())
                } else {
                    self.path.clone()
                },
            ));
        } else {
            self.action(action);
        }
    }
    fn resize_grid(&mut self, value: &str) -> Result<(), String> {
        let (w, h) = parse_dimensions(value)?;
        let mut grid = Grid::new(w, h)?;
        for y in 0..h.min(self.grid.height()) {
            for x in 0..w.min(self.grid.width()) {
                grid.set(x, y, self.grid.alive(x, y))?;
            }
        }
        grid.generation = self.grid.generation;
        self.grid = grid;
        self.clamp_cursor();
        Ok(())
    }
    fn dialog_key(&mut self, key: W) {
        let Some((action, mut value)) = self.dialog.take() else {
            return;
        };
        match key {
            0xff1b => {
                self.status = "Cancelled".into();
                return;
            }
            0xff0d => {
                if action == 13 {
                    self.status = match self.resize_grid(&value) {
                        Ok(()) => format!("Grid resized to {}", value),
                        Err(e) => e,
                    };
                } else if !value.trim().is_empty() {
                    self.path = value;
                    self.action(action);
                } else {
                    self.status = "Path cannot be empty".into();
                }
                return;
            }
            0xff08 => {
                value.pop();
            }
            0x20..=0x7e if value.len() < 1024 => value.push(key as u8 as char),
            _ => {}
        }
        self.dialog = Some((action, value));
    }
    fn pointer(&mut self, x: i32, y: i32, button: u32) {
        self.cursor = None;
        if self.dialog.is_some() {
            return;
        }
        if button == 1 && (34..59).contains(&y) && x >= 18 && (x - 18) % 73 < 68 {
            let i = (x - 18) / 73;
            if i < 10 {
                self.begin_action(i);
            }
        } else if button == 1
            && (82..103).contains(&y)
            && (18..618).contains(&x)
            && (x - 18) % 150 < 145
        {
            self.begin_action(10 + (x - 18) / 150);
        } else if x >= LEFT
            && y >= TOP
            && y < TOP + self.grid_height()
            && x < LEFT + self.grid_width()
            && (button == 1 || button == 3)
        {
            let (cx, cy) = (
                ((x - LEFT) / self.zoom) as usize,
                ((y - TOP) / self.zoom) as usize,
            );
            let (cols, rows) = self.visible_cells();
            if cx < self.grid.width().min(cols) && cy < self.grid.height().min(rows) {
                self.running = false;
                let _ = self.grid.set(cx, cy, button == 1);
            }
        }
    }
    fn action(&mut self, i: i32) {
        match i {
            0 => self.running = !self.running,
            1 => {
                self.running = false;
                self.grid.step(self.rule, self.boundary);
            }
            2 => {
                self.running = false;
                self.grid.clear();
            }
            3 => {
                self.running = false;
                self.grid.clear();
                self.seed = self.seed.wrapping_add(1);
                let _ = self.grid.fill_random(self.seed, 30);
            }
            4 => self.delay = (self.delay + 50).min(2000),
            5 => self.delay = self.delay.saturating_sub(50).max(50),
            6 => self.zoom = (self.zoom - 1).max(3),
            7 => self.zoom = (self.zoom + 1).min(24),
            8 => {
                self.running = false;
                let result = (|| -> Result<(), String> {
                    use std::io::Read;
                    let mut s = String::new();
                    std::fs::File::open(&self.path)
                        .map_err(|e| e.to_string())?
                        .take(1_000_001)
                        .read_to_string(&mut s)
                        .map_err(|e| e.to_string())?;
                    if s.len() > 1_000_000 {
                        return Err("RLE file too large".into());
                    }
                    let p = Pattern::parse(&s)?;
                    if p.width > 256 || p.height > 256 {
                        return Err("GUI pattern exceeds 256 x 256".into());
                    }
                    let mut grid = Grid::new(p.width.max(60), p.height.max(36))?;
                    for &(x, y) in &p.cells {
                        grid.set(x, y, true)?;
                    }
                    self.grid = grid;
                    self.clamp_cursor();
                    if let Some(r) = p.rule {
                        self.rule = r;
                    }
                    Ok(())
                })();
                self.status = match result {
                    Ok(()) => format!("Loaded {}", self.path),
                    Err(e) => format!("Load: {e}"),
                };
            }
            9 => {
                let result = (|| -> std::io::Result<()> {
                    use std::io::Write;
                    let mut f = std::fs::OpenOptions::new()
                        .write(true)
                        .create_new(true)
                        .open(&self.path)?;
                    f.write_all(Pattern::from_grid(&self.grid).to_rle(self.rule).as_bytes())
                })();
                self.status = match result {
                    Ok(()) => format!("Saved {}", self.path),
                    Err(e) => format!("Save: {e} (existing files never overwritten)"),
                };
            }
            10 => {
                let current = RULES
                    .iter()
                    .position(|r| Rule::parse(r).ok() == Some(self.rule));
                self.rule = Rule::parse(RULES[current.map_or(0, |i| (i + 1) % RULES.len())])
                    .expect("built-in rule");
                self.status = format!("Rule: {}", self.rule);
            }
            11 => {
                self.boundary = match self.boundary {
                    Boundary::Wrap => Boundary::Fixed,
                    Boundary::Fixed => Boundary::Reflect,
                    Boundary::Reflect => Boundary::Wrap,
                };
                self.status = format!("Boundary: {}", self.boundary.name());
            }
            12 => {
                self.pattern = (self.pattern + 1) % PATTERNS.len();
                self.running = false;
                let (name, cells) = PATTERNS[self.pattern];
                let pw = cells.iter().map(|c| c.0 + 1).max().unwrap_or(0);
                let ph = cells.iter().map(|c| c.1 + 1).max().unwrap_or(0);
                if pw > self.grid.width() || ph > self.grid.height() {
                    self.status = format!("Pattern {name} does not fit grid");
                    return;
                }
                self.grid.clear();
                let x = (self.grid.width() - pw) / 2;
                let y = (self.grid.height() - ph) / 2;
                for &(dx, dy) in cells {
                    let _ = self.grid.set(x + dx, y + dy, true);
                }
                self.status = format!("Loaded built-in pattern: {name}");
            }
            _ => {}
        }
    }
}
fn parse_dimensions(value: &str) -> Result<(usize, usize), String> {
    let (w, h) = value.trim().split_once('x').ok_or("Use WIDTHxHEIGHT")?;
    let w: usize = w.trim().parse().map_err(|_| "Invalid width")?;
    let h: usize = h.trim().parse().map_err(|_| "Invalid height")?;
    if !(1..=256).contains(&w) || !(1..=256).contains(&h) {
        return Err("Grid dimensions must be 1..256".into());
    }
    Ok((w, h))
}
fn run() -> Result<(), String> {
    let mut a = App {
        grid: Grid::new(60, 36)?,
        width: WIDTH as i32,
        height: HEIGHT as i32,
        rule: Rule::default(),
        boundary: Boundary::Wrap,
        running: false,
        delay: 250,
        zoom: 12,
        seed: 42,
        path: std::env::args()
            .nth(1)
            .unwrap_or_else(|| "tessera.rle".into()),
        status: "Arrows move cursor | Enter toggle cell | L load | S save | Q quit".into(),
        cursor: None,
        pattern: 0,
        dialog: None,
    };
    for (x, y) in [(30, 16), (31, 17), (29, 18), (30, 18), (31, 18)] {
        a.grid.set(x, y, true)?;
    }
    unsafe {
        let d = XOpenDisplay(ptr::null());
        if d.is_null() {
            return Err("No X11 display; start X first and set DISPLAY".into());
        }
        XSetErrorHandler(record_x_error);
        let s = XDefaultScreen(d);
        let map = XDefaultColormap(d, s);
        let colors = (|| {
            Ok::<_, String>((
                color(d, map, "#eeeae1")?,
                color(d, map, "#292e32")?,
                color(d, map, "#faf8f2")?,
                color(d, map, "#386e65")?,
                color(d, map, "#d4d9d0")?,
            ))
        })();
        let (bg, ink, grid, live, button) = match colors {
            Ok(c) => c,
            Err(e) => {
                XCloseDisplay(d);
                return Err(e);
            }
        };
        let w = XCreateSimpleWindow(d, XRootWindow(d, s), 30, 30, WIDTH, HEIGHT, 1, ink, bg);
        let title = CString::new("TesseraGrid 0.3.1 - GNU/Hurd").unwrap();
        XStoreName(d, w, title.as_ptr());
        let mut close = XInternAtom(d, c"WM_DELETE_WINDOW".as_ptr(), 0);
        XSetWMProtocols(d, w, &mut close, 1);
        XSelectInput(d, w, (1 << 0) | (1 << 2) | (1 << 15) | (1 << 17));
        XMapWindow(d, w);
        XFlush(d);
        let g = XCreateGC(d, w, 0, ptr::null_mut());
        XSetGraphicsExposures(d, g, 0);
        let depth = XDefaultDepth(d, s) as u32;
        let mut ui = Ui {
            d,
            w,
            g,
            depth,
            pix_w: 0,
            pix_h: 0,
            back: None,
            bg,
            ink,
            grid,
            live,
            button,
        };
        ui.resize(WIDTH as i32, HEIGHT as i32);
        let mut last = Instant::now();
        let mut dirty = true;
        let mut destroyed = false;
        'outer: loop {
            while XPending(d) > 0 {
                let mut e = Event { pad: [0; 24] };
                XNextEvent(d, &mut e);
                match e.kind {
                    2 => {
                        let k = XLookupKeysym(&mut *e.key, 0);
                        if a.dialog.is_some() {
                            let shift = e.key.state & 1 != 0;
                            let symbol = XLookupKeysym(&mut *e.key, if shift { 1 } else { 0 });
                            a.dialog_key(symbol);
                            dirty = true;
                            continue;
                        }
                        match k {
                            0x71 | 0xff1b => break 'outer,
                            0x20 => a.action(0),
                            0x6e => a.action(1),
                            0x63 => a.action(2),
                            0x72 => a.action(3),
                            0x64 => a.action(4),
                            0x66 => a.action(5),
                            0x2d | 0xffad => a.action(6),
                            0x3d | 0x2b | 0xffab => a.action(7),
                            0x6c => a.begin_action(8),
                            0x73 => a.begin_action(9),
                            0x68 => a.begin_action(13),
                            0x75 => a.action(10),
                            0x62 => a.action(11),
                            0x67 => a.action(12),
                            0xff51..=0xff54 => {
                                let (x, y) = a.cursor.unwrap_or((0, 0));
                                let maxx =
                                    a.grid.width().min(a.visible_cells().0).saturating_sub(1);
                                let maxy =
                                    a.grid.height().min(a.visible_cells().1).saturating_sub(1);
                                a.cursor = Some(match k {
                                    0xff51 => (x.saturating_sub(1), y.min(maxy)),
                                    0xff52 => (x.min(maxx), y.saturating_sub(1)),
                                    0xff53 => ((x + 1).min(maxx), y.min(maxy)),
                                    _ => (x.min(maxx), (y + 1).min(maxy)),
                                });
                            }
                            0xff0d => {
                                if let Some((x, y)) = a.cursor {
                                    a.running = false;
                                    let alive = !a.grid.alive(x, y);
                                    let _ = a.grid.set(x, y, alive);
                                }
                            }
                            _ => {}
                        }
                        dirty = true;
                    }
                    4 => {
                        let b = &*e.button;
                        a.pointer(b.x, b.y, b.button);
                        dirty = true;
                    }
                    12 => dirty = true,
                    22 => {
                        a.width = e.configure.width.clamp(1, 32767);
                        a.height = e.configure.height.clamp(1, 32767);
                        a.clamp_cursor();
                        ui.resize(a.width, a.height);
                        dirty = true;
                    }

                    19 => {
                        XSetInputFocus(d, w, 1, 0);
                        dirty = true;
                    }
                    17 => {
                        destroyed = true;
                        break 'outer;
                    }
                    33 => {
                        if e.client.data[0] as W == close {
                            break 'outer;
                        }
                    }
                    _ => {}
                }
            }
            if a.running && last.elapsed() >= Duration::from_millis(a.delay) {
                a.grid.step(a.rule, a.boundary);
                last = Instant::now();
                dirty = true;
            }
            if dirty {
                a.clamp_cursor();
                ui.draw(&a);
                dirty = false;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        if let Some(back) = ui.back.take() {
            XFreePixmap(d, back.pix);
        }
        XFreeGC(d, g);
        if !destroyed {
            XDestroyWindow(d, w);
        }
        XCloseDisplay(d);
    }
    Ok(())
}
fn main() {
    if let Err(e) = run() {
        eprintln!("TesseraGrid X11: {e}");
        std::process::exit(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> App {
        App {
            grid: Grid::new(60, 36).unwrap(),
            width: WIDTH as i32,
            height: HEIGHT as i32,
            rule: Rule::default(),
            boundary: Boundary::Wrap,
            running: false,
            delay: 250,
            zoom: 12,
            seed: 42,
            path: "tessera.rle".into(),
            status: String::new(),
            cursor: None,
            pattern: 0,
            dialog: None,
        }
    }

    #[test]
    fn visible_cells_are_bounded_by_grid_and_viewport() {
        let a = app();
        let (cols, rows) = a.visible_cells();
        assert!(cols > 0 && rows > 0);
        assert!(cols <= a.grid.width() && rows <= a.grid.height());
    }

    #[test]
    fn cursor_clamps_into_visible_area() {
        let mut a = app();
        a.cursor = Some((usize::MAX, usize::MAX));
        a.clamp_cursor();
        let Some((x, y)) = a.cursor else {
            panic!("cursor should remain when the viewport is non-empty");
        };
        let (cols, rows) = a.visible_cells();
        assert!(x < cols && y < rows);
        assert!(x < a.grid.width() && y < a.grid.height());
    }

    #[test]
    fn cursor_drops_when_viewport_is_too_small() {
        let mut a = app();
        a.cursor = Some((3, 3));
        a.width = 10;
        a.height = 10;
        a.clamp_cursor();
        assert!(a.cursor.is_none());
    }

    #[test]
    fn parse_dimensions_enforce_1_to_256() {
        assert_eq!(parse_dimensions("1x1").unwrap(), (1, 1));
        assert_eq!(parse_dimensions(" 256 x 256 ").unwrap(), (256, 256));
        assert!(parse_dimensions("0x10").is_err());
        assert!(parse_dimensions("257x10").is_err());
        assert!(parse_dimensions("10x257").is_err());
        assert!(parse_dimensions("10").is_err());
        assert!(parse_dimensions("10x").is_err());
        assert!(parse_dimensions("ax10").is_err());
    }

    #[test]
    fn resize_grid_preserves_overlapping_cells_and_generation() {
        let mut a = app();
        a.grid.clear();
        a.grid.set(2, 2, true).unwrap();
        a.grid.set(59, 35, true).unwrap();
        let gen = a.grid.generation;
        a.resize_grid("40x20").unwrap();
        assert_eq!((a.grid.width(), a.grid.height()), (40, 20));
        assert!(a.grid.alive(2, 2));
        assert!(!a.grid.alive(59, 35));
        assert_eq!(a.grid.generation, gen);
        assert!(a.resize_grid("999x999").is_err());
        assert!(a.resize_grid("40x0").is_err());
    }

    #[test]
    fn step_action_pauses_and_advances_once() {
        let mut a = app();
        a.grid.clear();
        a.running = true;
        a.action(1);
        assert!(!a.running);
        assert_eq!(a.grid.generation, 1);
    }

    #[test]
    fn dialog_confirm_and_cancel_are_sound() {
        let mut a = app();
        a.begin_action(13);
        assert!(!a.running);
        assert!(a.dialog.is_some());
        a.dialog_key(0xff0d);
        assert!(a.dialog.is_none());
        assert_eq!((a.grid.width(), a.grid.height()), (60, 36));
        a.begin_action(13);
        a.dialog_key(0xff1b);
        assert!(a.dialog.is_none());
        assert_eq!(a.status, "Cancelled");
    }
}
