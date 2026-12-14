mod audio;

use audio::CarAudio;
use ggez::event::{self, EventHandler};
use ggez::graphics::{self, Color, DrawMode, DrawParam, Mesh};
use ggez::glam::Vec2;
use ggez::input::keyboard::{Key, KeyInput};
use ggez::winit::keyboard::NamedKey;
use ggez::{Context, ContextBuilder, GameResult};
use racing_core::{Input, Race};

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

    fn update_audio(&mut self) {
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
        // Simulate at 60 fps
        self.race.step(self.input, 1.0 / 60.0);
        self.update_audio();
        Ok(())
    }

    fn draw(&mut self, ctx: &mut Context) -> GameResult {
        let mut canvas = graphics::Canvas::from_frame(ctx, Color::from_rgb(0, 60, 0));

        // Draw the oval track background (light gray)
        let track_bg = Mesh::new_rectangle(
            ctx,
            DrawMode::fill(),
            graphics::Rect::new(0.0, 0.0, 1024.0, 768.0),
            Color::from_rgb(0, 60, 0),
        )
        .expect("track bg mesh");
        canvas.draw(&track_bg, DrawParam::default());

        // Draw player car (green circle)
        let player = Mesh::new_circle(
            ctx,
            DrawMode::fill(),
            Vec2::new(self.race.player.pos.x as f32, self.race.player.pos.y as f32),
            12.0,
            0.1,
            Color::from_rgb(0, 255, 0),
        )
        .expect("player mesh");
        canvas.draw(&player, DrawParam::default());

        // Draw AI car (red circle)
        let ai = Mesh::new_circle(
            ctx,
            DrawMode::fill(),
            Vec2::new(self.race.ai.pos.x as f32, self.race.ai.pos.y as f32),
            12.0,
            0.1,
            Color::from_rgb(255, 0, 0),
        )
        .expect("ai mesh");
        canvas.draw(&ai, DrawParam::default());

        canvas.finish(ctx)?;
        Ok(())
    }

    fn key_down_event(
        &mut self,
        _ctx: &mut Context,
        input: KeyInput,
        repeat: bool,
    ) -> GameResult {
        match input.event.logical_key {
            Key::Named(NamedKey::Escape) => return Ok(()), // quit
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
                    if !repeat {
                        if let Some(audio) = &self.audio {
                            audio.rev();
                        }
                    }
                }
                "r" | "R" => self.race.reset(),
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