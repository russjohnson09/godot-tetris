//! `gba_pong` — a tiny, functional Pong game for the Game Boy Advance,
//! written in Rust with the low-level [`gba`] crate (rust-console).
//!
//! This is the proof-of-concept ROM for the research in `../README.MD`:
//! it shows that a stock (nightly) Rust toolchain can compile a complete
//! game into a `.gba` file that runs in a real emulator (mGBA).
//!
//! Structure, following the `gba` crate's own `mode3_pong_example_game`:
//! the main loop updates the game at 60 Hz (one step per VBlank), and a
//! VBlank interrupt handler in IWRAM redraws the whole Mode 3 bitmap
//! framebuffer (paddles, ball, centre line, score pips) during blanking.
//!
//! Controls: D-pad Up/Down moves the left (cyan) paddle. The right
//! (orange) paddle is computer-controlled. First to 5 points takes the
//! "match", then the scores reset and play continues.
//!
//! [`gba`]: https://github.com/rust-console/gba

#![no_std]
#![no_main]

use core::fmt::Write as _;
use gba::prelude::*;

// --- Screen / gameplay constants (GBA Mode 3 is 240x160) -------------------

const WIDTH: i32 = 240;
const HEIGHT: i32 = 160;

const PADDLE_W: i32 = 4;
const PADDLE_H: i32 = 24;
const PADDLE_MARGIN: i32 = 8;
const PADDLE_SPEED: i32 = 2;
const AI_SPEED: i32 = 2;

const BALL_SIZE: i32 = 4;
const BALL_MAX_SPEED: i32 = 4;

const WIN_SCORE: u16 = 5;

// --- Shared game state ------------------------------------------------------
// Written by the main loop each frame, read by the VBlank draw handler.
// (`GbaCell` is the `gba` crate's volatile cell type for exactly this.)

#[link_section = ".ewram"]
static P1_Y: GbaCell<i32> = GbaCell::new(HEIGHT / 2 - PADDLE_H / 2);
#[link_section = ".ewram"]
static P2_Y: GbaCell<i32> = GbaCell::new(HEIGHT / 2 - PADDLE_H / 2);
#[link_section = ".ewram"]
static BALL_X: GbaCell<i32> = GbaCell::new(WIDTH / 2 - BALL_SIZE / 2);
#[link_section = ".ewram"]
static BALL_Y: GbaCell<i32> = GbaCell::new(HEIGHT / 2 - BALL_SIZE / 2);
#[link_section = ".ewram"]
static SCORE1: GbaCell<u16> = GbaCell::new(0);
#[link_section = ".ewram"]
static SCORE2: GbaCell<u16> = GbaCell::new(0);

// --- Drawing (runs in the VBlank handler, in IWRAM) -------------------------

#[link_section = ".iwram.draw_rect"]
fn draw_rect(x: i32, y: i32, w: i32, h: i32, colour: Color) {
    // Clip to the visible bitmap so callers never poke outside VRAM.
    let x0 = x.max(0);
    let y0 = y.max(0);
    let x1 = (x + w).min(WIDTH);
    let y1 = (y + h).min(HEIGHT);
    for yy in y0..y1 {
        for xx in x0..x1 {
            VIDEO3_VRAM.index(xx as usize, yy as usize).write(colour);
        }
    }
}

/// Draw `score` as a row of pips ending (or starting) at `edge_x`.
#[link_section = ".iwram.draw_score"]
fn draw_score(score: u16, edge_x: i32, growing_left: bool, colour: Color) {
    for i in 0..i32::from(score.min(WIN_SCORE)) {
        let pip_x = if growing_left {
            edge_x - (i + 1) * 8
        } else {
            edge_x + i * 8
        };
        draw_rect(pip_x, 6, 4, 8, colour);
    }
}

#[link_section = ".iwram.draw_sprites"]
extern "C" fn on_vblank(_bits: IrqBits) {
    let background = Color::from_rgb(4, 4, 16);
    let line_colour = Color::from_rgb(16, 16, 20);
    let player_colour = Color::CYAN;
    let opponent_colour = Color::from_rgb(31, 16, 0);
    let ball_colour = Color::YELLOW;

    video3_clear_to(background);

    // Centre dashed line.
    let mut y = 0;
    while y < HEIGHT {
        draw_rect(WIDTH / 2 - 1, y, 2, 8, line_colour);
        y += 16;
    }

    // Top/bottom walls.
    draw_rect(0, 0, WIDTH, 2, line_colour);
    draw_rect(0, HEIGHT - 2, WIDTH, 2, line_colour);

    // Paddles and ball.
    draw_rect(
        PADDLE_MARGIN,
        P1_Y.read(),
        PADDLE_W,
        PADDLE_H,
        player_colour,
    );
    draw_rect(
        WIDTH - PADDLE_MARGIN - PADDLE_W,
        P2_Y.read(),
        PADDLE_W,
        PADDLE_H,
        opponent_colour,
    );
    draw_rect(
        BALL_X.read(),
        BALL_Y.read(),
        BALL_SIZE,
        BALL_SIZE,
        ball_colour,
    );

    // Score pips either side of the centre line.
    draw_score(SCORE1.read(), WIDTH / 2 - 6, true, player_colour);
    draw_score(SCORE2.read(), WIDTH / 2 + 6, false, opponent_colour);
}

// --- Game logic (main loop, one step per frame) -----------------------------

struct Game {
    p1_y: i32,
    p2_y: i32,
    ball_x: i32,
    ball_y: i32,
    vx: i32,
    vy: i32,
    hits: u32,
    score1: u16,
    score2: u16,
}

impl Game {
    fn new() -> Self {
        let mut game = Self {
            p1_y: HEIGHT / 2 - PADDLE_H / 2,
            p2_y: HEIGHT / 2 - PADDLE_H / 2,
            ball_x: 0,
            ball_y: 0,
            vx: 2,
            vy: 1,
            hits: 0,
            score1: 0,
            score2: 0,
        };
        game.serve(1);
        game
    }

    /// Reset the ball to the centre, serving toward `dir` (+1 right, -1 left).
    fn serve(&mut self, dir: i32) {
        self.ball_x = WIDTH / 2 - BALL_SIZE / 2;
        self.ball_y = HEIGHT / 2 - BALL_SIZE / 2;
        self.vx = 2 * dir;
        // Alternate the serve angle so rallies don't repeat identically.
        self.vy = if (self.score1 + self.score2) % 2 == 0 {
            1
        } else {
            -1
        };
        self.hits = 0;
    }

    fn publish(&self) {
        P1_Y.write(self.p1_y);
        P2_Y.write(self.p2_y);
        BALL_X.write(self.ball_x);
        BALL_Y.write(self.ball_y);
        SCORE1.write(self.score1);
        SCORE2.write(self.score2);
    }

    fn update(&mut self, keys: KeyInput) {
        // Player: D-pad up/down.
        if keys.up() {
            self.p1_y -= PADDLE_SPEED;
        }
        if keys.down() {
            self.p1_y += PADDLE_SPEED;
        }
        self.p1_y = self.p1_y.clamp(2, HEIGHT - 2 - PADDLE_H);

        // Opponent AI: track the ball when it is coming this way,
        // otherwise drift back to centre.
        let p2_centre = self.p2_y + PADDLE_H / 2;
        let target = if self.vx > 0 {
            self.ball_y + BALL_SIZE / 2
        } else {
            HEIGHT / 2
        };
        if p2_centre < target - 2 {
            self.p2_y += AI_SPEED;
        } else if p2_centre > target + 2 {
            self.p2_y -= AI_SPEED;
        }
        self.p2_y = self.p2_y.clamp(2, HEIGHT - 2 - PADDLE_H);

        // Ball motion.
        self.ball_x += self.vx;
        self.ball_y += self.vy;

        // Walls.
        if self.ball_y < 2 {
            self.ball_y = 2;
            self.vy = self.vy.abs();
        } else if self.ball_y > HEIGHT - 2 - BALL_SIZE {
            self.ball_y = HEIGHT - 2 - BALL_SIZE;
            self.vy = -self.vy.abs();
        }

        // Paddle hits.
        let p2_x = WIDTH - PADDLE_MARGIN - PADDLE_W;
        let hits_p1 = self.vx < 0
            && self.ball_x <= PADDLE_MARGIN + PADDLE_W
            && self.ball_x + BALL_SIZE >= PADDLE_MARGIN
            && self.ball_y + BALL_SIZE >= self.p1_y
            && self.ball_y <= self.p1_y + PADDLE_H;
        let hits_p2 = self.vx > 0
            && self.ball_x + BALL_SIZE >= p2_x
            && self.ball_x <= p2_x + PADDLE_W
            && self.ball_y + BALL_SIZE >= self.p2_y
            && self.ball_y <= self.p2_y + PADDLE_H;
        if hits_p1 || hits_p2 {
            let paddle_y = if hits_p1 { self.p1_y } else { self.p2_y };
            // Aim the rebound by where on the paddle the ball landed.
            let offset = (self.ball_y + BALL_SIZE / 2) - (paddle_y + PADDLE_H / 2);
            self.vy = (offset / 6).clamp(-2, 2);
            // Rally speed-up: one extra px/frame every four hits, capped.
            self.hits += 1;
            let speed = self.vx.abs();
            let new_speed = if self.hits % 4 == 0 {
                (speed + 1).min(BALL_MAX_SPEED)
            } else {
                speed
            };
            self.vx = if self.vx < 0 { new_speed } else { -new_speed };
        }

        // Scoring.
        if self.ball_x < 0 {
            self.score2 += 1;
            if self.score2 >= WIN_SCORE {
                self.score1 = 0;
                self.score2 = 0;
            }
            self.serve(1);
        } else if self.ball_x > WIDTH - BALL_SIZE {
            self.score1 += 1;
            if self.score1 >= WIN_SCORE {
                self.score1 = 0;
                self.score2 = 0;
            }
            self.serve(-1);
        }
    }
}

// --- Entry point --------------------------------------------------------------

#[panic_handler]
fn panic_handler(info: &core::panic::PanicInfo) -> ! {
    #[cfg(debug_assertions)]
    if let Ok(mut logger) = MgbaBufferedLogger::try_new(MgbaMessageLevel::Fatal) {
        writeln!(logger, "gba_pong PANIC: {info}").ok();
    }
    #[cfg(not(debug_assertions))]
    let _ = info;
    loop {}
}

#[no_mangle]
extern "C" fn main() -> ! {
    // Mode 3 bitmap on BG2 — the whole framebuffer is plain VRAM.
    DISPCNT.write(
        DisplayControl::new()
            .with_video_mode(VideoMode::_3)
            .with_show_bg2(true),
    );

    // Redraw the framebuffer from the VBlank interrupt (in IWRAM).
    RUST_IRQ_HANDLER.write(Some(on_vblank));
    DISPSTAT.write(DisplayStatus::new().with_irq_vblank(true));
    IE.write(IrqBits::VBLANK);
    IME.write(true);

    if let Ok(mut logger) = MgbaBufferedLogger::try_new(MgbaMessageLevel::Debug) {
        writeln!(logger, "gba_pong: boot — Rust game running on the GBA").ok();
    }

    let mut game = Game::new();
    game.publish();

    loop {
        game.update(KEYINPUT.read());
        game.publish();
        VBlankIntrWait();
    }
}
