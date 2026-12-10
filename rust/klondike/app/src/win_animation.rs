//! "You won" celebration animation: the foundation cards take off one
//! by one, bounce around the window under gravity, and leave fading
//! coloured trails behind them — an homage to the classic solitaire
//! win animation.
//!
//! Everything here is pure animation state: no ggez types, no clocks
//! (`update` takes the frame delta the caller measured). `main.rs`
//! owns the lifetime (created when the game is won, dropped when it
//! stops being won) and `render.rs` draws the cards and trails from
//! the accessors below.

use crate::layout;
use klondike_core::{Card, KlondikeGame};
use std::time::Duration;

/// Delay between consecutive cards leaving their foundation pile.
pub const SPAWN_INTERVAL: Duration = Duration::from_millis(60);
/// How often a flying card drops a trail ghost.
pub const TRAIL_INTERVAL: Duration = Duration::from_millis(90);
/// How long a trail ghost stays visible before it fades out.
pub const TRAIL_LIFETIME: Duration = Duration::from_millis(650);

const GRAVITY: f32 = 980.0;
/// Fraction of vertical speed kept on a floor bounce.
const RESTITUTION: f32 = 0.88;
/// A floor bounce weaker than this is boosted to this speed, so cards
/// keep bouncing instead of settling in a heap on the floor.
const MIN_BOUNCE_SPEED: f32 = 360.0;
/// A bounce that nearly kills the horizontal speed gets this much back.
const MIN_HORIZONTAL_SPEED: f32 = 140.0;
/// Physics sub-step cap, so a long frame cannot tunnel through a wall.
const MAX_STEP: Duration = Duration::from_millis(8);

/// Trail ghost colours (RGB), cycled through in spawn order.
pub const TRAIL_COLORS: [(u8, u8, u8); 6] = [
    (222, 64, 64),
    (238, 150, 44),
    (240, 205, 64),
    (84, 180, 84),
    (64, 130, 220),
    (160, 90, 200),
];

/// A card that has left its foundation and is bouncing around.
#[derive(Clone, Debug)]
pub struct FlyingCard {
    pub card: Card,
    /// Top-left corner, in window coordinates.
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    /// Floor/wall/ceiling bounces so far (drives a little variety in
    /// later bounce speeds, and lets tests observe bounces).
    pub bounces: u32,
    trail_elapsed: Duration,
    seed: u64,
}

/// One fading remnant dropped by a flying card.
#[derive(Clone, Debug)]
pub struct TrailGhost {
    pub x: f32,
    pub y: f32,
    /// Index into [`TRAIL_COLORS`].
    pub color_index: usize,
    pub age: Duration,
}

impl TrailGhost {
    /// Opacity multiplier: 1 when dropped, 0 at the end of its life.
    pub fn alpha(&self) -> f32 {
        let fraction = self.age.as_secs_f32() / TRAIL_LIFETIME.as_secs_f32();
        (1.0 - fraction).clamp(0.0, 1.0)
    }
}

pub struct WinAnimation {
    elapsed: Duration,
    /// Cards still on their foundations, in launch order.
    queue: Vec<Card>,
    next_to_spawn: usize,
    flying: Vec<FlyingCard>,
    ghosts: Vec<TrailGhost>,
    spawned_per_foundation: [usize; 4],
    ghost_counter: usize,
}

impl WinAnimation {
    /// Builds the animation from the game's foundation piles (a won
    /// game has all 52 cards there). Cards launch top-card-first,
    /// round-robin across the four piles — King of Spades, King of
    /// Hearts, …, then Queens — so every pile empties together.
    pub fn new(game: &KlondikeGame) -> WinAnimation {
        let mut queue = Vec::new();
        let max_len = game.foundations.iter().map(Vec::len).max().unwrap_or(0);
        for depth in 0..max_len {
            for pile in &game.foundations {
                if depth < pile.len() {
                    queue.push(pile[pile.len() - 1 - depth]);
                }
            }
        }
        WinAnimation {
            elapsed: Duration::ZERO,
            queue,
            next_to_spawn: 0,
            flying: Vec::new(),
            ghosts: Vec::new(),
            spawned_per_foundation: [0; 4],
            ghost_counter: 0,
        }
    }

    /// Advances the animation by `dt` (the caller caps it, so a hitch
    /// cannot fling cards across the window in one step).
    pub fn update(&mut self, dt: Duration) {
        for ghost in &mut self.ghosts {
            ghost.age += dt;
        }
        self.ghosts.retain(|ghost| ghost.age < TRAIL_LIFETIME);

        self.elapsed += dt;
        self.spawn_due_cards();

        let mut remaining = dt;
        let mut drops: Vec<(f32, f32)> = Vec::new();
        while remaining > Duration::ZERO {
            let step = remaining.min(MAX_STEP);
            drops.clear();
            for card in &mut self.flying {
                if step_flying_card(card, step) {
                    drops.push((card.x, card.y));
                }
            }
            for (x, y) in drops.drain(..) {
                let color_index = self.ghost_counter % TRAIL_COLORS.len();
                self.ghost_counter += 1;
                self.ghosts.push(TrailGhost {
                    x,
                    y,
                    color_index,
                    age: Duration::ZERO,
                });
            }
            remaining -= step;
        }
    }

    pub fn flying_cards(&self) -> &[FlyingCard] {
        &self.flying
    }

    pub fn ghosts(&self) -> &[TrailGhost] {
        &self.ghosts
    }

    /// Cards launched from foundation `index` so far. The renderer
    /// hides that many top cards of the pile, so foundations visibly
    /// empty as the animation proceeds.
    pub fn spawned_from_foundation(&self, index: usize) -> usize {
        self.spawned_per_foundation[index]
    }

    fn spawn_due_cards(&mut self) {
        while self.next_to_spawn < self.queue.len() {
            let due_at = SPAWN_INTERVAL * self.next_to_spawn as u32;
            if self.elapsed < due_at {
                break;
            }
            let card = self.queue[self.next_to_spawn];
            let index = self.next_to_spawn;
            self.next_to_spawn += 1;
            self.spawned_per_foundation[card.suit.index()] += 1;
            self.flying.push(launch_card(card, index));
        }
    }
}

/// Advances one flying card by `step` (gravity, motion, wall
/// bounces) and reports whether it dropped a trail ghost this step.
fn step_flying_card(card: &mut FlyingCard, step: Duration) -> bool {
    let dt = step.as_secs_f32();
    card.vy += GRAVITY * dt;
    card.x += card.vx * dt;
    card.y += card.vy * dt;
    bounce_walls(card);

    card.trail_elapsed += step;
    if card.trail_elapsed >= TRAIL_INTERVAL {
        card.trail_elapsed -= TRAIL_INTERVAL;
        return true;
    }
    false
}

/// Reflects a card off the window edges. The floor bounce loses a
/// little energy but is boosted back up to [`MIN_BOUNCE_SPEED`], and
/// horizontal speed is floored too, so the celebration never dies
/// down to a pile of resting cards.
fn bounce_walls(card: &mut FlyingCard) {
    let max_x = layout::WINDOW_WIDTH - layout::CARD_WIDTH;
    let max_y = layout::WINDOW_HEIGHT - layout::CARD_HEIGHT;
    if card.x < 0.0 {
        card.x = 0.0;
        card.vx = card.vx.abs();
        card.bounces += 1;
    } else if card.x > max_x {
        card.x = max_x;
        card.vx = -card.vx.abs();
        card.bounces += 1;
    }
    if card.y < 0.0 {
        card.y = 0.0;
        card.vy = card.vy.abs();
        card.bounces += 1;
    } else if card.y > max_y {
        card.y = max_y;
        card.vy = -card.vy.abs() * RESTITUTION;
        if card.vy.abs() < MIN_BOUNCE_SPEED {
            card.vy = -MIN_BOUNCE_SPEED * (0.85 + 0.35 * unit(card.seed));
        }
        if card.vx.abs() < MIN_HORIZONTAL_SPEED {
            let direction = if card.vx < 0.0 { -1.0 } else { 1.0 };
            card.vx = direction * MIN_HORIZONTAL_SPEED;
        }
        card.bounces += 1;
    }
}

/// The starting state for the `index`-th card to launch: it leaves
/// from its foundation pile, heading across the window (left piles
/// launch right, right piles launch left) and slightly downwards,
/// then gravity takes over.
fn launch_card(card: Card, index: usize) -> FlyingCard {
    let (x, y) = layout::foundation_pos(card.suit.index());
    let seed = index as u64 * 2;
    let horizontal = 240.0 + 220.0 * unit(seed);
    let vx = if card.suit.index() < 2 {
        horizontal
    } else {
        -horizontal
    };
    FlyingCard {
        card,
        x,
        y,
        vx,
        vy: 140.0 + 180.0 * unit(seed + 1),
        bounces: 0,
        trail_elapsed: Duration::ZERO,
        seed: seed + 1,
    }
}

/// Deterministic pseudo-random fraction in `0..1` (SplitMix64
/// finalizer over a counter), so every card gets a stable, varied
/// launch speed and bounce boost without a randomness dependency.
fn unit(seed: u64) -> f32 {
    let mut z = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    ((z >> 11) as f64 / (1u64 << 53) as f64) as f32
}

#[cfg(test)]
mod tests {
    use super::*;
    use klondike_core::{GameConfig, Source, Suit};

    fn won_game() -> KlondikeGame {
        let mut game = KlondikeGame::debug_one_move_from_win(GameConfig::default());
        assert!(game.move_to_foundation(Source::Tableau { pile: 0, start: 0 }));
        assert!(game.is_won());
        game
    }

    fn step(anim: &mut WinAnimation, frames: u32) {
        for _ in 0..frames {
            anim.update(Duration::from_millis(16));
        }
    }

    fn total_spawned(anim: &WinAnimation) -> usize {
        (0..4).map(|i| anim.spawned_from_foundation(i)).sum()
    }

    #[test]
    fn nothing_is_flying_before_the_first_update() {
        let anim = WinAnimation::new(&won_game());
        assert!(anim.flying_cards().is_empty());
        assert_eq!(total_spawned(&anim), 0);
        for index in 0..4 {
            assert_eq!(anim.spawned_from_foundation(index), 0);
        }
    }

    #[test]
    fn all_52_cards_launch_kings_first_round_robin() {
        let mut anim = WinAnimation::new(&won_game());
        step(&mut anim, 400); // comfortably past 52 * SPAWN_INTERVAL
        assert_eq!(total_spawned(&anim), 52);
        assert_eq!(anim.flying_cards().len(), 52);
        for index in 0..4 {
            assert_eq!(anim.spawned_from_foundation(index), 13);
        }
        let launched: Vec<Card> = anim.flying_cards().iter().map(|c| c.card).collect();
        assert_eq!(launched[0], Card::new(Suit::Spades, 13, true));
        assert_eq!(launched[1], Card::new(Suit::Hearts, 13, true));
        assert_eq!(launched[2], Card::new(Suit::Diamonds, 13, true));
        assert_eq!(launched[3], Card::new(Suit::Clubs, 13, true));
        assert_eq!(launched[4], Card::new(Suit::Spades, 12, true));
        assert_eq!(launched[51], Card::new(Suit::Clubs, 1, true));
    }

    #[test]
    fn spawned_counts_always_sum_to_the_flying_cards() {
        let mut anim = WinAnimation::new(&won_game());
        for _ in 0..50 {
            anim.update(Duration::from_millis(16));
            let spawned: usize = (0..4).map(|i| anim.spawned_from_foundation(i)).sum();
            assert_eq!(spawned, anim.flying_cards().len());
            assert!(spawned <= 52);
        }
    }

    #[test]
    fn flying_cards_stay_in_the_window_and_keep_bouncing() {
        let mut anim = WinAnimation::new(&won_game());
        let max_x = layout::WINDOW_WIDTH - layout::CARD_WIDTH;
        let max_y = layout::WINDOW_HEIGHT - layout::CARD_HEIGHT;
        for _ in 0..900 {
            // ~14 simulated seconds: long enough for many bounces.
            anim.update(Duration::from_millis(16));
            for card in anim.flying_cards() {
                assert!(
                    card.x >= 0.0 && card.x <= max_x,
                    "x out of bounds: {card:?}"
                );
                assert!(
                    card.y >= 0.0 && card.y <= max_y,
                    "y out of bounds: {card:?}"
                );
            }
        }
        assert_eq!(anim.flying_cards().len(), 52);
        // Every card has bounced and none has come to rest: the
        // minimum bounce speeds keep the celebration going.
        for card in anim.flying_cards() {
            assert!(card.bounces > 0, "card never bounced: {card:?}");
            assert!(card.vx.abs() >= MIN_HORIZONTAL_SPEED);
        }
    }

    #[test]
    fn trails_spawn_behind_cards_and_expire() {
        let mut anim = WinAnimation::new(&won_game());
        step(&mut anim, 30);
        assert!(!anim.ghosts().is_empty());
        for ghost in anim.ghosts() {
            assert!(ghost.age < TRAIL_LIFETIME);
            assert!(ghost.x >= 0.0 && ghost.y >= 0.0);
            assert!(ghost.alpha() > 0.0 && ghost.alpha() <= 1.0);
        }
        // An old ghost is pruned on the next update (a zero step, so
        // no new ghosts are spawned to mask the removal).
        anim.ghosts.push(TrailGhost {
            x: 0.0,
            y: 0.0,
            color_index: 0,
            age: TRAIL_LIFETIME,
        });
        let before = anim.ghosts().len();
        anim.update(Duration::ZERO);
        assert_eq!(anim.ghosts().len(), before - 1);
        assert!(anim.ghosts().iter().all(|g| g.age < TRAIL_LIFETIME));
    }

    #[test]
    fn animation_from_an_empty_game_has_no_cards() {
        let game = KlondikeGame::empty(GameConfig::default());
        let mut anim = WinAnimation::new(&game);
        step(&mut anim, 10);
        assert!(anim.flying_cards().is_empty());
        assert_eq!(total_spawned(&anim), 0);
    }

    #[test]
    fn launch_speeds_vary_between_cards() {
        let mut anim = WinAnimation::new(&won_game());
        anim.update(Duration::from_millis(16 * 5));
        let speeds: Vec<f32> = anim.flying_cards().iter().map(|c| c.vx.abs()).collect();
        assert!(speeds.len() >= 2);
        assert!(speeds.windows(2).any(|pair| pair[0] != pair[1]));
    }
}
