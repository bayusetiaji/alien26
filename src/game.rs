//! Game state, simulation and rendering for ALIEN 26.

use macroquad::prelude::*;

use crate::audio::Sfx;
use crate::rng::Rng;
use crate::sprites::{self, AlienKind};

pub const WIDTH: f32 = 960.0;
pub const HEIGHT: f32 = 720.0;

const COLS: usize = 11;
const ROWS: usize = 5;
const ALIEN_SX: f32 = 50.0;
const ALIEN_SY: f32 = 42.0;
const ALIEN_PX: f32 = 3.0;
const ALIEN_STEP: f32 = 9.0;
const ALIEN_DROP: f32 = 18.0;
const EDGE: f32 = 30.0;

const PLAYER_PX: f32 = 3.0;
const PLAYER_Y: f32 = 644.0;
const PLAYER_HALF_W: f32 = 19.5;
const PLAYER_SPEED: f32 = 365.0;

const BULLET_SPEED: f32 = 920.0;

const BUNKER_CELL: f32 = 6.0;
const BUNKER_COLS: usize = 13;
const BUNKER_ROWS: usize = 9;
const BUNKER_W: f32 = BUNKER_COLS as f32 * BUNKER_CELL;
const BUNKER_Y: f32 = 532.0;

const UFO_Y: f32 = 74.0;
const UFO_W: f32 = 48.0;
const UFO_H: f32 = 21.0;

const HIGH_SCORE_FILE: &str = "alien26.highscore";
const EXTRA_SHIP_EVERY: u32 = 4_000;

const BUNKER_SHAPE: [&str; BUNKER_ROWS] = [
    "..XXXXXXXXX..",
    ".XXXXXXXXXXX.",
    "XXXXXXXXXXXXX",
    "XXXXXXXXXXXXX",
    "XXXXXXXXXXXXX",
    "XXXXXXXXXXXXX",
    "XXXX.....XXXX",
    "XXX.......XXX",
    "XX.........XX",
];

const SHIELD_COLOR: Color = Color::new(0.35, 0.95, 0.5, 1.0);

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Title,
    Playing,
    Paused,
    LevelClear,
    GameOver,
}

#[derive(Clone, Copy)]
struct Player {
    x: f32,
    lives: i32,
    cooldown: f32,
    invuln: f32,
}

#[derive(Clone, Copy)]
struct Alien {
    kind: AlienKind,
    col: usize,
    row: usize,
    alive: bool,
}

#[derive(Clone, Copy)]
struct Bullet {
    x: f32,
    y: f32,
}

#[derive(Clone, Copy)]
struct Bomb {
    x: f32,
    y: f32,
    vy: f32,
    phase: f32,
}

#[derive(Clone, Copy)]
struct Ufo {
    x: f32,
    dir: f32,
    points: u32,
}

struct Particle {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    life: f32,
    max_life: f32,
    color: Color,
    size: f32,
}

struct FloatText {
    text: String,
    x: f32,
    y: f32,
    life: f32,
    color: Color,
}

struct Star {
    x: f32,
    y: f32,
    size: f32,
    phase: f32,
    speed: f32,
}

struct Bunker {
    x: f32,
    y: f32,
    cells: Vec<bool>,
}

impl Bunker {
    fn new(x: f32, y: f32) -> Self {
        let mut cells = vec![false; BUNKER_COLS * BUNKER_ROWS];
        for (row, line) in BUNKER_SHAPE.iter().enumerate() {
            for (col, ch) in line.bytes().enumerate() {
                cells[row * BUNKER_COLS + col] = ch == b'X';
            }
        }
        Self { x, y, cells }
    }

    /// Finds the first cell hit by a swept projectile rectangle.
    /// `upward` selects the bottom-most hit cell (player shot) or the
    /// top-most one (falling bomb).
    fn probe(&self, x0: f32, x1: f32, top: f32, bottom: f32, upward: bool) -> Option<(f32, f32)> {
        let half = BUNKER_CELL * 0.5;
        let mut best: Option<(f32, f32)> = None;

        for row in 0..BUNKER_ROWS {
            for col in 0..BUNKER_COLS {
                if !self.cells[row * BUNKER_COLS + col] {
                    continue;
                }
                let cx = self.x + col as f32 * BUNKER_CELL + half;
                let cy = self.y + row as f32 * BUNKER_CELL + half;

                let overlaps =
                    x1 > cx - half && x0 < cx + half && bottom > cy - half && top < cy + half;
                if !overlaps {
                    continue;
                }

                let better = match best {
                    None => true,
                    Some((_, by)) => {
                        if upward {
                            cy > by
                        } else {
                            cy < by
                        }
                    }
                };
                if better {
                    best = Some((cx, cy));
                }
            }
        }

        best
    }

    fn carve(&mut self, x: f32, y: f32, radius: f32) {
        let half = BUNKER_CELL * 0.5;
        let radius_sq = radius * radius;

        for row in 0..BUNKER_ROWS {
            for col in 0..BUNKER_COLS {
                let index = row * BUNKER_COLS + col;
                if !self.cells[index] {
                    continue;
                }
                let cx = self.x + col as f32 * BUNKER_CELL + half;
                let cy = self.y + row as f32 * BUNKER_CELL + half;
                if (cx - x).powi(2) + (cy - y).powi(2) <= radius_sq {
                    self.cells[index] = false;
                }
            }
        }
    }

    fn draw(&self) {
        for row in 0..BUNKER_ROWS {
            let shade = 0.72 + 0.28 * (1.0 - row as f32 / BUNKER_ROWS as f32);
            for col in 0..BUNKER_COLS {
                if !self.cells[row * BUNKER_COLS + col] {
                    continue;
                }
                let color = Color::new(0.3 * shade, 0.95 * shade, 0.48 * shade, 1.0);
                draw_rectangle(
                    self.x + col as f32 * BUNKER_CELL + 0.4,
                    self.y + row as f32 * BUNKER_CELL + 0.4,
                    BUNKER_CELL - 0.8,
                    BUNKER_CELL - 0.8,
                    color,
                );
            }
        }
    }
}

pub struct Game {
    state: State,
    time: f32,
    rng: Rng,

    player: Player,
    aliens: Vec<Alien>,
    grid_x: f32,
    grid_y: f32,
    direction: f32,
    step_timer: f32,
    anim_frame: usize,

    bullet: Option<Bullet>,
    bombs: Vec<Bomb>,
    ufo: Option<Ufo>,
    ufo_timer: f32,
    bomb_timer: f32,

    shields: Vec<Bunker>,
    particles: Vec<Particle>,
    texts: Vec<FloatText>,
    stars: Vec<Star>,

    level: u32,
    score: u32,
    hi_score: u32,
    next_extra: u32,

    state_timer: f32,
    flash: f32,

    sfx: Sfx,
}

impl Game {
    pub async fn new() -> Self {
        let mut rng = Rng::new(seed());
        let stars = (0..110)
            .map(|_| Star {
                x: rng.range(0.0, WIDTH),
                y: rng.range(0.0, HEIGHT),
                size: rng.range(1.0, 2.6),
                phase: rng.range(0.0, std::f32::consts::TAU),
                speed: rng.range(0.6, 2.2),
            })
            .collect();

        Self {
            state: State::Title,
            time: 0.0,
            rng,
            player: Player {
                x: WIDTH * 0.5,
                lives: 3,
                cooldown: 0.0,
                invuln: 0.0,
            },
            aliens: Vec::new(),
            grid_x: 0.0,
            grid_y: 0.0,
            direction: 1.0,
            step_timer: 0.0,
            anim_frame: 0,
            bullet: None,
            bombs: Vec::new(),
            ufo: None,
            ufo_timer: 18.0,
            bomb_timer: 1.8,
            shields: Vec::new(),
            particles: Vec::new(),
            texts: Vec::new(),
            stars,
            level: 1,
            score: 0,
            hi_score: load_high_score(),
            next_extra: EXTRA_SHIP_EVERY,
            state_timer: 0.0,
            flash: 0.0,
            sfx: Sfx::new().await,
        }
    }

    pub fn update(&mut self, dt: f32) {
        self.time += dt;
        self.flash = (self.flash - dt * 2.5).max(0.0);

        match self.state {
            State::Title => {
                if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
                    self.start_game();
                } else if is_key_pressed(KeyCode::M) {
                    self.sfx.toggle_mute();
                } else if is_key_pressed(KeyCode::Escape) {
                    save_high_score(self.hi_score);
                    macroquad::miniquad::window::quit();
                }
            }
            State::Playing => {
                if is_key_pressed(KeyCode::P) || is_key_pressed(KeyCode::Escape) {
                    self.state = State::Paused;
                    return;
                }
                if is_key_pressed(KeyCode::M) {
                    self.sfx.toggle_mute();
                }
                self.update_playing(dt);
            }
            State::Paused => {
                if is_key_pressed(KeyCode::P)
                    || is_key_pressed(KeyCode::Escape)
                    || is_key_pressed(KeyCode::Enter)
                {
                    self.state = State::Playing;
                }
            }
            State::LevelClear => {
                self.update_effects(dt);
                self.state_timer -= dt;
                if self.state_timer <= 0.0 {
                    save_high_score(self.hi_score);
                    self.level += 1;
                    self.spawn_level();
                    self.state = State::Playing;
                }
            }
            State::GameOver => {
                self.update_effects(dt);
                self.state_timer += dt;
                if self.state_timer > 0.9
                    && (is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space))
                {
                    self.start_game();
                }
            }
        }
    }

    fn start_game(&mut self) {
        self.score = 0;
        self.level = 1;
        self.next_extra = EXTRA_SHIP_EVERY;
        self.player = Player {
            x: WIDTH * 0.5,
            lives: 3,
            cooldown: 0.0,
            invuln: 1.2,
        };
        self.flash = 0.0;
        self.spawn_level();
        self.state = State::Playing;
    }

    fn spawn_level(&mut self) {
        self.aliens = Vec::with_capacity(COLS * ROWS);
        for row in 0..ROWS {
            for col in 0..COLS {
                self.aliens.push(Alien {
                    kind: kind_for_row(row),
                    col,
                    row,
                    alive: true,
                });
            }
        }

        let grid_width = (COLS - 1) as f32 * ALIEN_SX + 36.0;
        self.grid_x = (WIDTH - grid_width) * 0.5;
        self.grid_y = 116.0 + ((self.level.saturating_sub(1) as f32) * 12.0).min(60.0);

        self.direction = 1.0;
        self.anim_frame = 0;
        self.step_timer = 0.7;
        self.bullet = None;
        self.bombs.clear();
        self.ufo = None;
        self.ufo_timer = self.rng.range(12.0, 21.0);
        self.bomb_timer = self.rng.range(1.2, 2.1);
        self.particles.clear();
        self.texts.clear();
        self.shields = make_bunkers();
    }

    fn update_playing(&mut self, dt: f32) {
        let mut dir = 0.0;
        if is_key_down(KeyCode::Left) || is_key_down(KeyCode::A) {
            dir -= 1.0;
        }
        if is_key_down(KeyCode::Right) || is_key_down(KeyCode::D) {
            dir += 1.0;
        }
        self.player.x = (self.player.x + dir * PLAYER_SPEED * dt)
            .clamp(PLAYER_HALF_W + 16.0, WIDTH - PLAYER_HALF_W - 16.0);

        self.player.cooldown = (self.player.cooldown - dt).max(0.0);
        self.player.invuln = (self.player.invuln - dt).max(0.0);

        if is_key_down(KeyCode::Space) && self.bullet.is_none() && self.player.cooldown <= 0.0 {
            self.bullet = Some(Bullet {
                x: self.player.x,
                y: PLAYER_Y - 14.0,
            });
            self.player.cooldown = 0.24;
            self.sfx.shoot();
        }

        self.update_aliens(dt);
        self.spawn_bombs(dt);
        self.update_bullet(dt);
        self.update_bombs(dt);
        self.update_ufo(dt);
        self.update_effects(dt);

        if self.alive_count() == 0 {
            self.state = State::LevelClear;
            self.state_timer = 1.5;
            self.bullet = None;
            self.bombs.clear();
            self.sfx.level_clear();
        }
    }

    fn update_aliens(&mut self, dt: f32) {
        if self.alive_count() == 0 {
            return;
        }

        self.step_timer -= dt;
        if self.step_timer > 0.0 {
            return;
        }
        self.step_timer = self.step_interval();

        self.anim_frame ^= 1;
        self.sfx.march();

        let mut min_off = f32::MAX;
        let mut max_off = f32::MIN;
        let mut max_bottom = 0.0f32;

        for alien in &self.aliens {
            if !alien.alive {
                continue;
            }
            let pattern = sprites::invader(alien.kind, 0);
            let width = sprites::pattern_width(pattern, ALIEN_PX);
            let height = sprites::pattern_height(pattern, ALIEN_PX);
            let off_x = alien.col as f32 * ALIEN_SX;
            min_off = min_off.min(off_x);
            max_off = max_off.max(off_x + width);
            max_bottom = max_bottom.max(alien.row as f32 * ALIEN_SY + height);
        }

        if min_off > max_off {
            return;
        }

        let next_x = self.grid_x + ALIEN_STEP * self.direction;
        if next_x + max_off > WIDTH - EDGE || next_x + min_off < EDGE {
            self.grid_y += ALIEN_DROP;
            self.direction = -self.direction;
        } else {
            self.grid_x = next_x;
        }

        if self.grid_y + max_bottom > PLAYER_Y - 4.0 {
            self.game_over();
        }
    }

    fn step_interval(&self) -> f32 {
        let alive_fraction = self.alive_count() as f32 / (COLS * ROWS) as f32;
        let base = (0.58 - 0.04 * self.level.saturating_sub(1) as f32).max(0.17);
        (base * (0.28 + 0.72 * alive_fraction)).max(0.055)
    }

    fn spawn_bombs(&mut self, dt: f32) {
        self.bomb_timer -= dt;
        let max_bombs = (2 + self.level as usize).min(5);
        if self.bomb_timer > 0.0 || self.bombs.len() >= max_bombs {
            return;
        }

        self.bomb_timer = (1.55 - 0.06 * self.level as f32).max(0.55) * self.rng.range(0.7, 1.35);

        // Pick a random column and fire from its lowest surviving alien.
        let mut shooters: Vec<usize> = Vec::new();
        for col in 0..COLS {
            let mut best: Option<usize> = None;
            for (index, alien) in self.aliens.iter().enumerate() {
                if !alien.alive || alien.col != col {
                    continue;
                }
                let lower = best.is_none_or(|b| alien.row > self.aliens[b].row);
                if lower {
                    best = Some(index);
                }
            }
            if let Some(index) = best {
                shooters.push(index);
            }
        }

        if shooters.is_empty() {
            return;
        }

        let alien = self.aliens[shooters[self.rng.below(shooters.len())]];
        let (ax, ay, aw, ah) = alien_rect(self.grid_x, self.grid_y, alien);
        let vy = 240.0 + self.level as f32 * 12.0 + self.rng.range(0.0, 36.0);

        self.bombs.push(Bomb {
            x: ax + aw * 0.5,
            y: ay + ah,
            vy,
            phase: self.rng.range(0.0, std::f32::consts::TAU),
        });
    }

    fn update_bullet(&mut self, dt: f32) {
        let Some(mut bullet) = self.bullet.take() else {
            return;
        };

        let previous_y = bullet.y;
        bullet.y -= BULLET_SPEED * dt;

        let x0 = bullet.x - 2.0;
        let x1 = bullet.x + 2.0;
        let top = bullet.y;
        let bottom = previous_y + 12.0;

        // Mystery ship.
        if let Some(ufo) = self.ufo
            && x1 > ufo.x
            && x0 < ufo.x + UFO_W
            && bottom > UFO_Y
            && top < UFO_Y + UFO_H
        {
            let center = ufo.x + UFO_W * 0.5;
            let points = ufo.points;
            self.ufo = None;
            self.add_score(points);
            self.push_text(
                center,
                UFO_Y,
                format!("+{points}"),
                Color::new(1.0, 0.6, 0.2, 1.0),
            );
            burst(
                &mut self.particles,
                &mut self.rng,
                center,
                UFO_Y + 10.0,
                Color::new(1.0, 0.5, 0.2, 1.0),
                22,
            );
            self.sfx.invader_hit();
            return;
        }

        // Invaders.
        let grid_x = self.grid_x;
        let grid_y = self.grid_y;
        let mut hit = None;
        for (index, alien) in self.aliens.iter().enumerate() {
            if !alien.alive {
                continue;
            }
            let (ax, ay, aw, ah) = alien_rect(grid_x, grid_y, *alien);
            if x1 > ax && x0 < ax + aw && bottom > ay && top < ay + ah {
                hit = Some(index);
                break;
            }
        }

        if let Some(index) = hit {
            let alien = self.aliens[index];
            self.aliens[index].alive = false;

            let (ax, ay, aw, ah) = alien_rect(grid_x, grid_y, alien);
            let points = alien.kind.points();
            let color = alien.kind.color();
            self.add_score(points);
            self.push_text(ax + aw * 0.5, ay, format!("+{points}"), color);
            burst(
                &mut self.particles,
                &mut self.rng,
                ax + aw * 0.5,
                ay + ah * 0.5,
                color,
                16,
            );
            self.sfx.invader_hit();
            return;
        }

        // Shields (player shots erode them from below, as in the original).
        let mut shield_hit = None;
        for bunker in &mut self.shields {
            if let Some((cx, cy)) = bunker.probe(x0, x1, top, bottom, true) {
                bunker.carve(cx, cy, 8.0);
                shield_hit = Some((cx, cy));
                break;
            }
        }
        if let Some((cx, cy)) = shield_hit {
            burst(&mut self.particles, &mut self.rng, cx, cy, SHIELD_COLOR, 5);
            self.sfx.invader_hit();
            return;
        }

        if bullet.y > 46.0 {
            self.bullet = Some(bullet);
        }
    }

    fn update_bombs(&mut self, dt: f32) {
        let mut index = 0;
        while index < self.bombs.len() {
            let (bx, by, previous_y) = {
                let bomb = &mut self.bombs[index];
                let previous = bomb.y;
                bomb.y += bomb.vy * dt;
                bomb.phase += dt * 16.0;
                (bomb.x, bomb.y, previous)
            };

            let x0 = bx - 3.0;
            let x1 = bx + 3.0;
            let top = previous_y;
            let bottom = by + 12.0;

            let player_hit = self.player.invuln <= 0.0
                && x1 > self.player.x - PLAYER_HALF_W
                && x0 < self.player.x + PLAYER_HALF_W
                && bottom > PLAYER_Y
                && top < PLAYER_Y + 24.0;

            if player_hit {
                burst(
                    &mut self.particles,
                    &mut self.rng,
                    self.player.x,
                    PLAYER_Y + 12.0,
                    Color::new(0.45, 1.0, 0.6, 1.0),
                    28,
                );
                self.flash = 1.0;
                self.player.lives -= 1;
                self.player.invuln = 2.2;
                self.sfx.player_hit();
                self.bombs.remove(index);

                if self.player.lives <= 0 {
                    self.game_over();
                }
                continue;
            }

            let mut shield_hit = None;
            for bunker in &mut self.shields {
                if let Some((cx, cy)) = bunker.probe(x0, x1, top, bottom, false) {
                    bunker.carve(cx, cy, 13.0);
                    shield_hit = Some((cx, cy));
                    break;
                }
            }
            if let Some((cx, cy)) = shield_hit {
                burst(&mut self.particles, &mut self.rng, cx, cy, SHIELD_COLOR, 5);
                self.bombs.remove(index);
                continue;
            }

            if by > HEIGHT - 8.0 {
                self.bombs.remove(index);
                continue;
            }

            index += 1;
        }
    }

    fn update_ufo(&mut self, dt: f32) {
        if let Some(mut ufo) = self.ufo {
            ufo.x += ufo.dir * 150.0 * dt;
            if ufo.x < -60.0 || ufo.x > WIDTH + 20.0 {
                self.ufo = None;
            } else {
                self.ufo = Some(ufo);
            }
            return;
        }

        self.ufo_timer -= dt;
        if self.ufo_timer <= 0.0 {
            let dir = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
            let x = if dir > 0.0 { -50.0 } else { WIDTH + 10.0 };
            let table = [50, 100, 150, 200, 300];
            let points = table[self.rng.below(table.len())];
            self.ufo = Some(Ufo { x, dir, points });
            self.ufo_timer = self.rng.range(15.0, 25.0);
        }
    }

    fn update_effects(&mut self, dt: f32) {
        for particle in &mut self.particles {
            particle.x += particle.vx * dt;
            particle.y += particle.vy * dt;
            let drag = (1.0 - 2.8 * dt).max(0.0);
            particle.vx *= drag;
            particle.vy *= drag;
            particle.life -= dt;
        }
        self.particles.retain(|particle| particle.life > 0.0);

        for text in &mut self.texts {
            text.y -= 28.0 * dt;
            text.life -= dt;
        }
        self.texts.retain(|text| text.life > 0.0);
    }

    fn add_score(&mut self, amount: u32) {
        self.score += amount;
        if self.score > self.hi_score {
            self.hi_score = self.score;
        }

        while self.score >= self.next_extra {
            self.next_extra += EXTRA_SHIP_EVERY;
            self.player.lives += 1;
            self.push_text(
                self.player.x,
                PLAYER_Y - 34.0,
                "EXTRA SHIP".to_owned(),
                Color::new(0.45, 1.0, 0.6, 1.0),
            );
            self.sfx.level_clear();
        }
    }

    fn push_text(&mut self, x: f32, y: f32, text: String, color: Color) {
        self.texts.push(FloatText {
            text,
            x,
            y,
            life: 1.0,
            color,
        });
    }

    fn game_over(&mut self) {
        if self.state == State::GameOver {
            return;
        }
        self.state = State::GameOver;
        self.state_timer = 0.0;
        self.flash = 1.0;
        self.sfx.game_over();
        save_high_score(self.hi_score);
    }

    fn alive_count(&self) -> usize {
        self.aliens.iter().filter(|alien| alien.alive).count()
    }

    pub fn draw(&self) {
        clear_background(Color::new(0.015, 0.018, 0.03, 1.0));
        self.draw_stars();

        match self.state {
            State::Title => self.draw_title(),
            State::Playing | State::Paused | State::LevelClear | State::GameOver => {
                self.draw_game();
                match self.state {
                    State::Paused => self.draw_pause_overlay(),
                    State::LevelClear => self.draw_level_clear_overlay(),
                    State::GameOver => self.draw_game_over_overlay(),
                    _ => {}
                }
            }
        }

        draw_scanlines();
    }

    fn draw_stars(&self) {
        for star in &self.stars {
            let twinkle = (self.time * star.speed + star.phase).sin() * 0.35 + 0.65;
            let color = Color::new(0.62 * twinkle, 0.72 * twinkle, 0.95 * twinkle, 0.6);
            draw_rectangle(star.x, star.y, star.size, star.size, color);
        }
    }

    fn draw_game(&self) {
        self.draw_hud();
        for bunker in &self.shields {
            bunker.draw();
        }
        self.draw_aliens();
        if let Some(ufo) = self.ufo {
            self.draw_ufo(ufo);
        }
        if let Some(bullet) = &self.bullet {
            self.draw_bullet(bullet);
        }
        for bomb in &self.bombs {
            self.draw_bomb(bomb);
        }
        self.draw_player();
        self.draw_particles();
        self.draw_float_texts();
        self.draw_lives();

        if self.flash > 0.0 {
            draw_rectangle(
                0.0,
                0.0,
                WIDTH,
                HEIGHT,
                Color::new(1.0, 0.15, 0.2, self.flash * 0.22),
            );
        }
    }

    fn draw_hud(&self) {
        let label = Color::new(0.5, 0.62, 0.78, 1.0);
        let value = Color::new(0.9, 0.97, 1.0, 1.0);

        draw_text("SCORE", 24.0, 27.0, 17.0, label);
        draw_text(format!("{:06}", self.score), 24.0, 53.0, 26.0, value);

        draw_text_at_center(
            &format!("HI-SCORE {:06}", self.hi_score),
            WIDTH * 0.5,
            53.0,
            23.0,
            Color::new(0.95, 0.78, 0.32, 1.0),
        );

        draw_text(
            format!("WAVE {:02}", self.level),
            WIDTH - 150.0,
            53.0,
            23.0,
            Color::new(0.45, 0.9, 0.95, 1.0),
        );

        draw_rectangle(
            24.0,
            64.0,
            WIDTH - 48.0,
            1.0,
            Color::new(0.12, 0.3, 0.36, 0.85),
        );
    }

    fn draw_aliens(&self) {
        for alien in &self.aliens {
            if !alien.alive {
                continue;
            }
            let pattern = sprites::invader(alien.kind, self.anim_frame);
            let (x, y, _, _) = alien_rect(self.grid_x, self.grid_y, *alien);
            let color = alien.kind.color();
            let width = sprites::pattern_width(pattern, ALIEN_PX);
            let height = sprites::pattern_height(pattern, ALIEN_PX);

            draw_rectangle(
                x - 3.0,
                y - 3.0,
                width + 6.0,
                height + 6.0,
                Color::new(color.r, color.g, color.b, 0.055),
            );
            sprites::draw_pixels(pattern, x, y, ALIEN_PX, color);
        }
    }

    fn draw_ufo(&self, ufo: Ufo) {
        draw_rectangle(
            ufo.x - 4.0,
            UFO_Y - 3.0,
            UFO_W + 8.0,
            UFO_H + 6.0,
            Color::new(1.0, 0.35, 0.2, 0.08),
        );
        sprites::draw_pixels(
            sprites::UFO,
            ufo.x,
            UFO_Y,
            3.0,
            Color::new(1.0, 0.45, 0.25, 1.0),
        );
    }

    fn draw_bullet(&self, bullet: &Bullet) {
        draw_rectangle(
            bullet.x - 5.0,
            bullet.y - 6.0,
            10.0,
            22.0,
            Color::new(0.4, 1.0, 0.9, 0.14),
        );
        draw_rectangle(
            bullet.x - 1.5,
            bullet.y - 8.0,
            3.0,
            18.0,
            Color::new(0.88, 1.0, 1.0, 1.0),
        );
    }

    fn draw_bomb(&self, bomb: &Bomb) {
        let wobble = (self.time * 24.0 + bomb.phase).sin() * 2.0;
        draw_rectangle(
            bomb.x - 6.0 + wobble,
            bomb.y - 3.0,
            12.0,
            4.0,
            Color::new(1.0, 0.4, 0.2, 0.12),
        );
        sprites::draw_pixels(
            sprites::BOMB,
            bomb.x - 4.5 + wobble,
            bomb.y,
            3.0,
            Color::new(1.0, 0.45, 0.3, 1.0),
        );
    }

    fn draw_player(&self) {
        let blinking = self.player.invuln > 0.0 && (self.time * 12.0) as i32 % 2 == 0;
        if blinking {
            return;
        }

        let x = self.player.x - PLAYER_HALF_W;
        draw_rectangle(
            x - 4.0,
            PLAYER_Y - 3.0,
            PLAYER_HALF_W * 2.0 + 8.0,
            27.0,
            Color::new(0.3, 1.0, 0.5, 0.08),
        );
        sprites::draw_pixels(
            sprites::PLAYER,
            x,
            PLAYER_Y,
            PLAYER_PX,
            Color::new(0.4, 1.0, 0.55, 1.0),
        );
    }

    fn draw_particles(&self) {
        for particle in &self.particles {
            let alpha = (particle.life / particle.max_life).clamp(0.0, 1.0);
            draw_rectangle(
                particle.x - particle.size * 0.5,
                particle.y - particle.size * 0.5,
                particle.size,
                particle.size,
                Color::new(particle.color.r, particle.color.g, particle.color.b, alpha),
            );
        }
    }

    fn draw_float_texts(&self) {
        for text in &self.texts {
            let alpha = text.life.min(1.0);
            draw_text_at_center(
                &text.text,
                text.x,
                text.y,
                17.0,
                Color::new(text.color.r, text.color.g, text.color.b, alpha),
            );
        }
    }

    fn draw_lives(&self) {
        draw_text(
            "LIVES",
            24.0,
            HEIGHT - 36.0,
            15.0,
            Color::new(0.5, 0.62, 0.78, 1.0),
        );

        let lives = self.player.lives.clamp(0, 6);
        for i in 0..lives {
            sprites::draw_pixels(
                sprites::PLAYER,
                22.0 + i as f32 * 42.0,
                HEIGHT - 29.0,
                2.0,
                Color::new(0.35, 0.9, 0.5, 0.85),
            );
        }

        let mute = if self.sfx.muted() { "MUTED" } else { "M: MUTE" };
        draw_text(
            mute,
            WIDTH - 100.0,
            HEIGHT - 20.0,
            14.0,
            Color::new(0.35, 0.45, 0.6, 1.0),
        );
    }

    fn draw_title(&self) {
        let frame = (self.time * 2.0) as usize % 2;
        let sway = (self.time * 0.9).sin() * 10.0;

        draw_text_at_center(
            "ALIEN 26",
            WIDTH * 0.5,
            196.0,
            96.0,
            Color::new(0.08, 0.32, 0.2, 1.0),
        );
        draw_text_at_center(
            "ALIEN 26",
            WIDTH * 0.5,
            190.0,
            96.0,
            Color::new(0.5, 1.0, 0.65, 1.0),
        );
        draw_text_at_center(
            "A SPACE INVADERS TRIBUTE",
            WIDTH * 0.5,
            230.0,
            21.0,
            Color::new(0.55, 0.75, 0.92, 1.0),
        );

        let showcase = [
            (AlienKind::Squid, "30 PTS"),
            (AlienKind::Crab, "20 PTS"),
            (AlienKind::Octopus, "10 PTS"),
        ];
        for (index, (kind, label)) in showcase.iter().enumerate() {
            let pattern = sprites::invader(*kind, frame);
            let width = sprites::pattern_width(pattern, 3.0);
            let center = WIDTH * 0.5 + (index as f32 - 1.0) * 220.0 + sway;
            let x = center - width * 0.5;
            sprites::draw_pixels(pattern, x, 300.0, 3.0, kind.color());
            draw_text_at_center(
                label,
                center,
                342.0,
                16.0,
                Color::new(0.55, 0.68, 0.82, 1.0),
            );
        }

        if (self.time * 2.0) as i32 % 2 == 0 {
            draw_text_at_center(
                "PRESS ENTER TO START",
                WIDTH * 0.5,
                468.0,
                30.0,
                Color::new(1.0, 0.84, 0.4, 1.0),
            );
        }

        let controls = Color::new(0.55, 0.68, 0.82, 1.0);
        draw_text_at_center(
            "MOVE  A / D   OR   ARROWS",
            WIDTH * 0.5,
            536.0,
            19.0,
            controls,
        );
        draw_text_at_center(
            "FIRE  SPACE        PAUSE  P / ESC",
            WIDTH * 0.5,
            566.0,
            19.0,
            controls,
        );
        draw_text_at_center(
            &format!("HI-SCORE  {:06}", self.hi_score),
            WIDTH * 0.5,
            636.0,
            22.0,
            Color::new(0.95, 0.78, 0.32, 1.0),
        );

        let sound = if self.sfx.muted() {
            "SOUND OFF"
        } else {
            "M  SOUND ON / OFF"
        };
        draw_text_at_center(
            sound,
            WIDTH * 0.5,
            680.0,
            15.0,
            Color::new(0.35, 0.45, 0.6, 1.0),
        );
    }

    fn draw_pause_overlay(&self) {
        self.dim(0.55);
        draw_text_at_center(
            "PAUSED",
            WIDTH * 0.5,
            344.0,
            62.0,
            Color::new(0.6, 1.0, 0.7, 1.0),
        );
        draw_text_at_center(
            "PRESS P TO RESUME",
            WIDTH * 0.5,
            396.0,
            22.0,
            Color::new(0.82, 0.9, 1.0, 1.0),
        );
    }

    fn draw_level_clear_overlay(&self) {
        self.dim(0.35);
        draw_text_at_center(
            &format!("WAVE {} CLEARED", self.level),
            WIDTH * 0.5,
            336.0,
            52.0,
            Color::new(0.5, 1.0, 0.62, 1.0),
        );
        draw_text_at_center(
            "GET READY...",
            WIDTH * 0.5,
            384.0,
            22.0,
            Color::new(0.82, 0.9, 1.0, 0.9),
        );
    }

    fn draw_game_over_overlay(&self) {
        self.dim(0.5);

        // Semi-transparent panel keeps the result readable while the
        // battle stays faintly visible behind it.
        let panel_x = WIDTH * 0.5 - 280.0;
        let panel_y = 204.0;
        let panel_w = 560.0;
        let panel_h = 320.0;

        draw_rectangle(
            panel_x + 6.0,
            panel_y + 6.0,
            panel_w,
            panel_h,
            Color::new(0.0, 0.0, 0.0, 0.32),
        );
        draw_rectangle(
            panel_x,
            panel_y,
            panel_w,
            panel_h,
            Color::new(0.0, 0.0, 0.0, 0.55),
        );
        draw_rectangle_lines(
            panel_x,
            panel_y,
            panel_w,
            panel_h,
            2.0,
            Color::new(1.0, 0.35, 0.42, 0.8),
        );
        draw_rectangle_lines(
            panel_x + 7.0,
            panel_y + 7.0,
            panel_w - 14.0,
            panel_h - 14.0,
            1.0,
            Color::new(1.0, 0.35, 0.42, 0.22),
        );

        draw_text_at_center(
            "GAME OVER",
            WIDTH * 0.5,
            318.0,
            72.0,
            Color::new(1.0, 0.35, 0.42, 1.0),
        );
        draw_text_at_center(
            &format!("FINAL SCORE  {:06}", self.score),
            WIDTH * 0.5,
            378.0,
            27.0,
            Color::new(0.92, 0.96, 1.0, 1.0),
        );
        draw_text_at_center(
            &format!("HI-SCORE  {:06}", self.hi_score),
            WIDTH * 0.5,
            416.0,
            21.0,
            Color::new(0.95, 0.78, 0.32, 1.0),
        );

        if self.state_timer > 0.9 && (self.time * 2.0) as i32 % 2 == 0 {
            draw_text_at_center(
                "PRESS ENTER TO PLAY AGAIN",
                WIDTH * 0.5,
                474.0,
                23.0,
                Color::new(1.0, 0.85, 0.4, 1.0),
            );
        }
    }

    fn dim(&self, alpha: f32) {
        draw_rectangle(0.0, 0.0, WIDTH, HEIGHT, Color::new(0.0, 0.008, 0.03, alpha));
    }
}

impl AlienKind {
    fn points(self) -> u32 {
        match self {
            AlienKind::Squid => 30,
            AlienKind::Crab => 20,
            AlienKind::Octopus => 10,
        }
    }

    fn color(self) -> Color {
        match self {
            AlienKind::Squid => Color::new(0.95, 0.4, 0.75, 1.0),
            AlienKind::Crab => Color::new(0.4, 0.85, 1.0, 1.0),
            AlienKind::Octopus => Color::new(0.8, 0.95, 0.4, 1.0),
        }
    }
}

fn kind_for_row(row: usize) -> AlienKind {
    match row {
        0 => AlienKind::Squid,
        1 | 2 => AlienKind::Crab,
        _ => AlienKind::Octopus,
    }
}

fn alien_rect(grid_x: f32, grid_y: f32, alien: Alien) -> (f32, f32, f32, f32) {
    let pattern = sprites::invader(alien.kind, 0);
    (
        grid_x + alien.col as f32 * ALIEN_SX,
        grid_y + alien.row as f32 * ALIEN_SY,
        sprites::pattern_width(pattern, ALIEN_PX),
        sprites::pattern_height(pattern, ALIEN_PX),
    )
}

fn make_bunkers() -> Vec<Bunker> {
    (0..4)
        .map(|i| {
            let center = WIDTH * (i as f32 + 0.5) / 4.0;
            Bunker::new(center - BUNKER_W * 0.5, BUNKER_Y)
        })
        .collect()
}

fn burst(particles: &mut Vec<Particle>, rng: &mut Rng, x: f32, y: f32, color: Color, count: usize) {
    for _ in 0..count {
        let angle = rng.range(0.0, std::f32::consts::TAU);
        let speed = rng.range(35.0, 260.0);
        let life = rng.range(0.25, 0.75);
        particles.push(Particle {
            x,
            y,
            vx: angle.cos() * speed,
            vy: angle.sin() * speed,
            life,
            max_life: life,
            color,
            size: rng.range(2.0, 4.5),
        });
    }
}

fn draw_text_at_center(text: &str, x: f32, y: f32, size: f32, color: Color) {
    let metrics = measure_text(text, None, size as u16, 1.0);
    draw_text(text, x - metrics.width * 0.5, y, size, color);
}

fn draw_scanlines() {
    for y in (0..HEIGHT as i32).step_by(4) {
        draw_rectangle(0.0, y as f32, WIDTH, 2.0, Color::new(0.0, 0.0, 0.0, 0.07));
    }
}

fn seed() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos() as u64)
        .unwrap_or(0x9E37_79B9_7F4A_7C15)
}

fn load_high_score() -> u32 {
    std::fs::read_to_string(HIGH_SCORE_FILE)
        .ok()
        .and_then(|contents| contents.trim().parse::<u32>().ok())
        .unwrap_or(0)
}

fn save_high_score(score: u32) {
    let _ = std::fs::write(HIGH_SCORE_FILE, format!("{score}\n"));
}
