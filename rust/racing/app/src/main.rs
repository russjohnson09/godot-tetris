mod audio;

use audio::CarAudio;
use ggez::event::{self, EventHandler};
use ggez::glam::Vec2;
use ggez::graphics::{self, Color, DrawMode, DrawParam, Mesh, Text};
use ggez::input::keyboard::{Key, KeyInput};
use ggez::winit::keyboard::NamedKey;
use ggez::{Context, ContextBuilder, GameResult};
use racing_core::{Input, Race, RaceState, Track, Winner, TOTAL_LAPS};
use std::f64::consts::TAU;

struct RacingApp {
    race: Race,
    input: Input,
    audio: Option<CarAudio>,
}

impl RacingApp {
    fn new() -> GameResult<Self> {
        Ok(RacingApp {
            race: Race::new(),
            input: Input::default(),
            // Silent when no audio device is available (see audio.rs).
            audio: CarAudio::new(),
        })
    }

    /// What happens the moment the race finishes: the revving engine
    /// stops (loop paused, any rev/skid clip cut) instead of droning
    /// on at the frozen final speed.
    fn on_race_finished(&mut self) {
        let winner = match self.race.state {
            RaceState::Finished { winner } => Some(winner),
            RaceState::Racing => None,
        };
        if let Some(audio) = &self.audio {
            // Stop the revving engine (and cut any rev/skid still
            // sounding), then play the finish jingle for the winner.
            audio.stop_engine();
            audio.stop_one_shots();
            match winner {
                Some(Winner::Player) => audio.play_win_jingle(),
                Some(Winner::Ai) => audio.play_lose_jingle(),
                None => {}
            }
        }
    }

    /// Starts a fresh race (R anytime; Enter once finished): resets
    /// the simulation and resumes the engine loop stopped by
    /// `on_race_finished`.
    fn restart_race(&mut self) {
        self.race.reset();
        if let Some(audio) = &self.audio {
            audio.start_engine();
        }
    }

    fn update_audio(&mut self) {
        // Once finished the engine has been stopped (see
        // `on_race_finished`); keep it silent — no pitch updates and
        // no skid clips over the results screen.
        if self.race.state != RaceState::Racing {
            return;
        }
        let speed = self.race.player.speed;
        let braking = self.input.brake > 0.0;
        if let Some(audio) = &mut self.audio {
            audio.update_engine(speed);
            audio.skid(speed, braking);
        }
    }
}

impl EventHandler for RacingApp {
    fn update(&mut self, _ctx: &mut Context) -> GameResult {
        // Simulate at 60 fps; on the racing->finished transition,
        // stop the engine/rev sounds (see `on_race_finished`).
        let was_racing = self.race.state == RaceState::Racing;
        self.race.step(self.input, 1.0 / 60.0);
        if was_racing && self.race.state != RaceState::Racing {
            self.on_race_finished();
        }
        self.update_audio();
        Ok(())
    }

    fn draw(&mut self, ctx: &mut Context) -> GameResult {
        let mut canvas = graphics::Canvas::from_frame(ctx, Color::from_rgb(0, 60, 0));

        draw_track(ctx, &mut canvas, &self.race.track);
        draw_car(
            ctx,
            &mut canvas,
            self.race.player.pos,
            self.race.player.heading,
            Color::from_rgb(0, 200, 0),
            Color::from_rgb(0, 110, 0),
        );
        draw_car(
            ctx,
            &mut canvas,
            self.race.ai.pos,
            self.race.ai.heading,
            Color::from_rgb(220, 40, 40),
            Color::from_rgb(130, 20, 20),
        );
        draw_controls_help(ctx, &mut canvas);
        draw_hud(ctx, &mut canvas, &self.race);
        draw_finish_banner(ctx, &mut canvas, self.race.state);

        canvas.finish(ctx)?;
        Ok(())
    }

    fn key_down_event(&mut self, ctx: &mut Context, input: KeyInput, repeat: bool) -> GameResult {
        match input.event.logical_key {
            // Actually quit: returning Ok(()) alone left the window open,
            // which made the documented/on-screen Esc control a no-op.
            Key::Named(NamedKey::Escape) => ctx.request_quit(),
            Key::Named(NamedKey::Enter) => {
                // Retry affordance: Enter restarts a finished race
                // (R restarts at any time — see the finish banner and
                // the on-screen controls list).
                if !repeat && self.race.state != RaceState::Racing {
                    self.restart_race();
                }
            }
            Key::Named(NamedKey::Space) => {
                if !repeat {
                    if let Some(audio) = &self.audio {
                        audio.horn();
                    }
                }
            }
            Key::Named(NamedKey::ArrowUp) => self.input.throttle = 1.0,
            Key::Named(NamedKey::ArrowDown) => self.input.brake = 1.0,
            Key::Named(NamedKey::ArrowLeft) => self.input.steer = -1.0,
            Key::Named(NamedKey::ArrowRight) => self.input.steer = 1.0,
            Key::Character(c) => match c.as_str() {
                "w" | "W" => self.input.throttle = 1.0,
                "s" | "S" => self.input.brake = 1.0,
                "a" | "A" => self.input.steer = -1.0,
                "d" | "D" => self.input.steer = 1.0,
                "c" | "C" => {
                    // No revving once finished (the engine has stopped).
                    if !repeat && self.race.state == RaceState::Racing {
                        if let Some(audio) = &self.audio {
                            audio.rev();
                        }
                    }
                }
                "r" | "R" => self.restart_race(),
                _ => {}
            },
            _ => {}
        }
        Ok(())
    }

    fn key_up_event(&mut self, _ctx: &mut Context, input: KeyInput) -> GameResult {
        match input.event.logical_key {
            Key::Named(NamedKey::ArrowUp) => self.input.throttle = 0.0,
            Key::Named(NamedKey::ArrowDown) => self.input.brake = 0.0,
            Key::Named(NamedKey::ArrowLeft) if self.input.steer < 0.0 => self.input.steer = 0.0,
            Key::Named(NamedKey::ArrowRight) if self.input.steer > 0.0 => self.input.steer = 0.0,
            Key::Character(c) => match c.as_str() {
                "w" | "W" => self.input.throttle = 0.0,
                "s" | "S" => self.input.brake = 0.0,
                "a" | "A" if self.input.steer < 0.0 => self.input.steer = 0.0,
                "d" | "D" if self.input.steer > 0.0 => self.input.steer = 0.0,
                _ => {}
            },
            _ => {}
        }
        Ok(())
    }
}

/// Draw the oval racetrack: grey road band between two white edge
/// lines, plus a chequered start/finish line across the road at
/// theta = 0. The car's collision boundary in `racing_core` uses the
/// same `road_half_width`, so what you see is where you cannot drive.
fn draw_track(ctx: &mut Context, canvas: &mut graphics::Canvas, track: &Track) {
    let road = Color::from_rgb(72, 72, 72);
    let edge = Color::WHITE;
    let half = track.road_half_width as f32;
    // Overlapping discs along the centreline form the road surface.
    for i in 0..120 {
        let theta = TAU * i as f64 / 120.0;
        draw_circle(ctx, canvas, track.point_at(theta, 0.0).0, half, road);
    }
    // White edge lines just inside the road boundary.
    for i in 0..180 {
        let theta = TAU * i as f64 / 180.0;
        for offset in [half - 3.0, -(half - 3.0)] {
            let (pos, _) = track.point_at(theta, offset as f64);
            draw_circle(ctx, canvas, pos, 2.5, edge);
        }
    }
    // Chequered start/finish line at theta = 0.
    let (_, heading) = track.point_at(0.0, 0.0);
    let tangent = racing_core::Vec2::from_angle(heading);
    let cell = 8.0;
    let mut col = 0;
    let mut lateral = -half + cell * 0.5;
    while lateral < half {
        for (row, along) in [(0, -cell * 0.5), (1, cell * 0.5)] {
            let (base, _) = track.point_at(0.0, lateral as f64);
            let p = base + tangent * along as f64;
            let color = if (col + row) % 2 == 0 {
                Color::WHITE
            } else {
                Color::BLACK
            };
            draw_rect(
                ctx,
                canvas,
                Vec2::new(p.x as f32, p.y as f32),
                heading as f32,
                cell,
                cell,
                color,
            );
        }
        lateral += cell;
        col += 1;
    }
}

/// Draw a top-down car at `pos` facing `heading`: four wheels, body,
/// cabin and windshield. `heading` uses the y-down convention of
/// `racing_core`, matching ggez's rotation direction.
fn draw_car(
    ctx: &mut Context,
    canvas: &mut graphics::Canvas,
    pos: racing_core::Vec2,
    heading: f64,
    body_color: Color,
    cabin_color: Color,
) {
    let center = Vec2::new(pos.x as f32, pos.y as f32);
    let rot = heading as f32;
    let at = |lx: f32, ly: f32| -> Vec2 {
        let (s, c) = rot.sin_cos();
        center + Vec2::new(lx * c - ly * s, lx * s + ly * c)
    };
    let wheel = Color::from_rgb(15, 15, 15);
    for (lx, ly) in [(10.0, -8.0), (10.0, 8.0), (-10.0, -8.0), (-10.0, 8.0)] {
        draw_rect(ctx, canvas, at(lx, ly), rot, 7.0, 3.5, wheel);
    }
    // Body with a slightly narrower nose.
    draw_rect(ctx, canvas, at(-2.0, 0.0), rot, 26.0, 14.0, body_color);
    draw_rect(ctx, canvas, at(13.0, 0.0), rot, 8.0, 11.0, body_color);
    // Cabin and windshield.
    draw_rect(ctx, canvas, at(-2.0, 0.0), rot, 12.0, 10.0, cabin_color);
    draw_rect(
        ctx,
        canvas,
        at(5.5, 0.0),
        rot,
        3.0,
        9.0,
        Color::from_rgba(170, 220, 255, 255),
    );
}

/// On-screen controls, mirroring `key_down_event`/`key_up_event` below
/// (and the table in `rust/racing/README.MD`).
const CONTROL_LINES: [&str; 9] = [
    "W / Up     Accelerate",
    "S / Down   Brake / reverse",
    "A / Left   Steer left",
    "D / Right  Steer right",
    "C          Rev engine",
    "Space      Horn",
    "R          Restart race",
    "Enter      Try again (finished)",
    "Esc        Quit",
];

/// Semi-transparent panel in the top-left grass area listing every key,
/// so the controls are discoverable without reading the README.
fn draw_controls_help(ctx: &mut Context, canvas: &mut graphics::Canvas) {
    let (w, h) = controls_panel_size();
    draw_rect(
        ctx,
        canvas,
        Vec2::new(8.0 + w / 2.0, 8.0 + h / 2.0),
        0.0,
        w,
        h,
        Color::from_rgba(0, 0, 0, 165),
    );
    draw_text_line(canvas, "Controls", 16.0, 12.0, 20.0, Color::YELLOW);
    for (i, line) in CONTROL_LINES.iter().enumerate() {
        draw_text_line(
            canvas,
            line,
            16.0,
            38.0 + i as f32 * 18.0,
            16.0,
            Color::WHITE,
        );
    }
}

/// HUD lines for the race state: current lap (of [`TOTAL_LAPS`]),
/// race position and elapsed time. Kept pure (no ggez types) so it
/// is unit-testable without a window.
fn hud_lines(race: &Race) -> [String; 3] {
    let lap = format!("Lap {}/{}", race.player_lap_display(), TOTAL_LAPS);
    let position = format!("Position: {}", ordinal(race.player_position()));
    let time = format!("Time: {:.1}s", race.elapsed);
    [lap, position, time]
}

fn ordinal(position: usize) -> &'static str {
    match position {
        1 => "1st",
        2 => "2nd",
        _ => "?",
    }
}

/// Semi-transparent HUD panel in the top-right corner with the lap
/// counter, race position and elapsed time.
fn draw_hud(ctx: &mut Context, canvas: &mut graphics::Canvas, race: &Race) {
    let (win_w, _) = ctx.gfx.drawable_size();
    let lines = hud_lines(race);
    let (panel_w, panel_h) = (150.0, 14.0 + lines.len() as f32 * 20.0 + 8.0);
    let x = win_w - panel_w - 8.0;
    draw_rect(
        ctx,
        canvas,
        Vec2::new(x + panel_w / 2.0, 8.0 + panel_h / 2.0),
        0.0,
        panel_w,
        panel_h,
        Color::from_rgba(0, 0, 0, 165),
    );
    for (i, line) in lines.iter().enumerate() {
        draw_text_line(
            canvas,
            line,
            x + 12.0,
            16.0 + i as f32 * 20.0,
            18.0,
            Color::WHITE,
        );
    }
}

/// Headline + prompt for the post-race banner, or `None` while
/// racing. The prompt advertises the retry keys (R anytime, Enter
/// once finished). Pure so the state mapping is unit-testable.
fn finish_banner(state: RaceState) -> Option<(&'static str, &'static str)> {
    match state {
        RaceState::Racing => None,
        RaceState::Finished {
            winner: Winner::Player,
        } => Some(("You Win!", "Press R or Enter to try again")),
        RaceState::Finished { winner: Winner::Ai } => {
            Some(("You Lose!", "Press R or Enter to try again"))
        }
    }
}

/// Centred post-race banner (once finished): headline plus the
/// try-again prompt, over a dark panel in the middle of the window.
fn draw_finish_banner(ctx: &mut Context, canvas: &mut graphics::Canvas, state: RaceState) {
    let Some((headline, prompt)) = finish_banner(state) else {
        return;
    };
    let (win_w, win_h) = ctx.gfx.drawable_size();
    let center = Vec2::new(win_w / 2.0, win_h / 2.0);
    draw_rect(
        ctx,
        canvas,
        center,
        0.0,
        470.0,
        130.0,
        Color::from_rgba(0, 0, 0, 205),
    );
    draw_text_centered(
        ctx,
        canvas,
        headline,
        center + Vec2::new(0.0, -24.0),
        40.0,
        Color::YELLOW,
    );
    draw_text_centered(
        ctx,
        canvas,
        prompt,
        center + Vec2::new(0.0, 30.0),
        22.0,
        Color::WHITE,
    );
}

/// Draws `text` centred on `center` (measured, so no guessing widths).
fn draw_text_centered(
    ctx: &mut Context,
    canvas: &mut graphics::Canvas,
    text: &str,
    center: Vec2,
    scale: f32,
    color: Color,
) {
    let mut label = Text::new(text.to_string());
    label.set_scale(scale);
    let (tw, th) = label
        .measure(&ctx.gfx)
        .map(|size| (size.x, size.y))
        .unwrap_or((0.0, 0.0));
    canvas.draw(
        &label,
        DrawParam::default()
            .dest(center - Vec2::new(tw / 2.0, th / 2.0))
            .color(color),
    );
}

fn controls_panel_size() -> (f32, f32) {
    // Title row + one row per control line, with padding.
    (232.0, 38.0 + CONTROL_LINES.len() as f32 * 18.0 + 8.0)
}

fn draw_text_line(
    canvas: &mut graphics::Canvas,
    text: &str,
    x: f32,
    y: f32,
    scale: f32,
    color: Color,
) {
    let mut label = Text::new(text.to_string());
    label.set_scale(scale);
    canvas.draw(
        &label,
        DrawParam::default().dest(Vec2::new(x, y)).color(color),
    );
}

fn draw_circle(
    ctx: &mut Context,
    canvas: &mut graphics::Canvas,
    pos: racing_core::Vec2,
    radius: f32,
    color: Color,
) {
    let mesh = Mesh::new_circle(
        ctx,
        DrawMode::fill(),
        Vec2::new(pos.x as f32, pos.y as f32),
        radius,
        0.1,
        color,
    )
    .expect("circle mesh");
    canvas.draw(&mesh, DrawParam::default());
}

/// Filled rectangle centred on `dest`, rotated by `rot` (radians,
/// y-down clockwise to match `racing_core` headings).
fn draw_rect(
    ctx: &mut Context,
    canvas: &mut graphics::Canvas,
    dest: Vec2,
    rot: f32,
    w: f32,
    h: f32,
    color: Color,
) {
    let mesh = Mesh::new_rectangle(
        ctx,
        DrawMode::fill(),
        graphics::Rect::new(-w / 2.0, -h / 2.0, w, h),
        color,
    )
    .expect("rect mesh");
    canvas.draw(&mesh, DrawParam::default().dest(dest).rotation(rot));
}

pub fn main() -> GameResult {
    let cb = ContextBuilder::new("racing", "ggez")
        .window_setup(ggez::conf::WindowSetup::default().title("Top-Down Racing"))
        .window_mode(
            ggez::conf::WindowMode::default()
                .dimensions(1024.0, 768.0)
                .resizable(true),
        );
    let (ctx, event_loop) = cb.build()?;
    let app = RacingApp::new()?;
    event::run(ctx, event_loop, app)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hud_shows_starting_lap_position_and_time() {
        let race = Race::new();
        let lines = hud_lines(&race);
        assert_eq!(lines[0], "Lap 1/3");
        assert_eq!(lines[1], "Position: 1st");
        assert_eq!(lines[2], "Time: 0.0s");
    }

    #[test]
    fn hud_advances_lap_and_position() {
        let mut race = Race::new();
        race.player.total_angle = TAU;
        race.elapsed = 12.34;
        let lines = hud_lines(&race);
        assert_eq!(lines[0], "Lap 2/3");
        assert_eq!(lines[1], "Position: 1st");
        assert_eq!(lines[2], "Time: 12.3s");

        // AI a full lap ahead on progress: player drops to 2nd.
        race.ai.theta = race.ai.start_theta + 2.0 * TAU;
        let lines = hud_lines(&race);
        assert_eq!(lines[1], "Position: 2nd");
    }

    #[test]
    fn ordinal_covers_first_second_and_unknown() {
        assert_eq!(ordinal(1), "1st");
        assert_eq!(ordinal(2), "2nd");
        assert_eq!(ordinal(3), "?");
    }

    #[test]
    fn finish_banner_only_shows_once_finished() {
        use racing_core::Winner;
        assert_eq!(finish_banner(RaceState::Racing), None);
        assert_eq!(
            finish_banner(RaceState::Finished {
                winner: Winner::Player
            }),
            Some(("You Win!", "Press R or Enter to try again"))
        );
        assert_eq!(
            finish_banner(RaceState::Finished { winner: Winner::Ai }),
            Some(("You Lose!", "Press R or Enter to try again"))
        );
    }

    #[test]
    fn finish_and_restart_are_safe_without_an_audio_device() {
        // In this environment there is no audio device, so the app's
        // `audio` is None; stopping the engine and restarting must
        // still be harmless no-ops (on a real desktop they pause/play
        // the rodio players). The transition logic in `update` is
        // covered by construction: `on_race_finished` only touches
        // `self.audio`.
        let mut app = RacingApp::new().expect("app constructs headless");
        app.on_race_finished();
        app.update_audio();
        app.restart_race();
        assert_eq!(app.race.state, RaceState::Racing);
        assert_eq!(app.race.elapsed, 0.0);
    }
}
