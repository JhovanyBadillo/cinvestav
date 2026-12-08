use crate::consts::{
    with_alpha, BALL, BG, CANVAS_H, GRAY, GREEN, PADDLE_H, PADDLE_W, PADDLE_Y, PLAY_LEFT,
    PLAY_RIGHT, WHITE,
};
use crate::font;
use crate::levels::{self, Brick, Rng};
use crate::renderer::Renderer;

const BASE_SPEED: f32 = 900.0;
const MAX_SPEED: f32 = 1600.0;
const PADDLE_KEY_SPEED: f32 = 1700.0;
const PHYS_DT: f32 = 1.0 / 480.0;
const START_LIVES: u32 = 5;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Phase {
    Ready,
    Playing,
    LifeLost(f32),
    LevelClear(f32),
    GameOver,
}

struct Ball {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
}

pub struct Game {
    phase: Phase,
    paused: bool,
    bricks: Vec<Brick>,
    ball: Ball,
    paddle_x: f32,
    pointer_x: Option<f32>,
    key_left: bool,
    key_right: bool,
    score: u32,
    lives: u32,
    level: u32,
    speed: f32,
    rng: Rng,
    accum: f32,
    time: f32,
}

impl Game {
    pub fn new(seed: u64, reference: bool) -> Self {
        let mut rng = Rng::new(seed);
        let bricks = if reference {
            levels::reference()
        } else {
            levels::generate(&mut rng)
        };

        let center = (PLAY_LEFT + PLAY_RIGHT) * 0.5;
        let mut game = Self {
            phase: Phase::Ready,
            paused: false,
            bricks,
            ball: Ball {
                x: center,
                y: PADDLE_Y - BALL * 0.5,
                vx: 0.0,
                vy: 0.0,
            },
            paddle_x: center - PADDLE_W * 0.5,
            pointer_x: Some(center),
            key_left: false,
            key_right: false,
            score: 0,
            lives: START_LIVES,
            level: 1,
            speed: BASE_SPEED,
            rng,
            accum: 0.0,
            time: 0.0,
        };
        game.reset_ball();
        game
    }

    pub fn set_pointer(&mut self, x: f32, _y: f32) {
        self.pointer_x = Some(x);
    }

    pub fn set_left(&mut self, pressed: bool) {
        self.key_left = pressed;
    }

    pub fn set_right(&mut self, pressed: bool) {
        self.key_right = pressed;
    }

    pub fn on_space(&mut self) {
        if self.paused {
            self.paused = false;
            return;
        }
        match self.phase {
            Phase::Ready => self.launch(),
            Phase::GameOver => self.restart(),
            _ => {}
        }
    }

    pub fn on_primary(&mut self) {
        self.on_space();
    }

    pub fn toggle_pause(&mut self) {
        if matches!(self.phase, Phase::Ready | Phase::Playing) {
            self.paused = !self.paused;
        }
    }

    pub fn pause_on_focus_loss(&mut self) {
        if matches!(self.phase, Phase::Ready | Phase::Playing) {
            self.paused = true;
        }
    }

    pub fn restart(&mut self) {
        self.score = 0;
        self.lives = START_LIVES;
        self.level = 1;
        self.speed = BASE_SPEED;
        self.accum = 0.0;
        self.paused = false;
        self.bricks = levels::generate(&mut self.rng);
        self.reset_ball();
        self.phase = Phase::Ready;
    }

    pub fn should_show_cursor(&self) -> bool {
        self.paused || matches!(self.phase, Phase::GameOver)
    }

    pub fn update(&mut self, dt: f32) {
        self.time += dt;
        if self.paused {
            return;
        }

        match self.phase {
            Phase::Ready | Phase::Playing => self.update_paddle(dt),
            Phase::LifeLost(t) => {
                self.update_paddle(dt);
                let t = t - dt;
                if t <= 0.0 {
                    if self.lives == 0 {
                        self.phase = Phase::GameOver;
                    } else {
                        self.reset_ball();
                        self.phase = Phase::Ready;
                    }
                } else {
                    self.phase = Phase::LifeLost(t);
                }
            }
            Phase::LevelClear(t) => {
                let t = t - dt;
                if t <= 0.0 {
                    self.next_level();
                } else {
                    self.phase = Phase::LevelClear(t);
                }
            }
            Phase::GameOver => {}
        }

        if self.phase == Phase::Playing {
            self.accum = (self.accum + dt).min(0.1);
            while self.accum >= PHYS_DT {
                self.accum -= PHYS_DT;
                self.step(PHYS_DT);
                if self.phase != Phase::Playing {
                    break;
                }
            }
        } else {
            self.accum = 0.0;
        }

        if self.phase == Phase::Ready {
            self.stick_ball();
        }
    }

    fn update_paddle(&mut self, dt: f32) {
        let dir = (self.key_right as i32 - self.key_left as i32) as f32;
        if dir != 0.0 {
            self.paddle_x += dir * PADDLE_KEY_SPEED * dt;
            self.pointer_x = Some(self.paddle_x + PADDLE_W * 0.5);
        } else if let Some(px) = self.pointer_x {
            let target = px - PADDLE_W * 0.5;
            let k = 1.0 - (-dt * 28.0).exp();
            self.paddle_x += (target - self.paddle_x) * k;
        }
        self.paddle_x = self.paddle_x.clamp(PLAY_LEFT, PLAY_RIGHT - PADDLE_W);
    }

    fn launch(&mut self) {
        if self.phase != Phase::Ready {
            return;
        }
        self.phase = Phase::Playing;
        let dir = if self.rng.chance(0.5) { -1.0 } else { 1.0 };
        let angle = 0.50 + self.rng.next_f32() * 0.25;
        self.ball.vx = dir * angle.sin() * self.speed;
        self.ball.vy = -angle.cos() * self.speed;
    }

    fn next_level(&mut self) {
        self.level += 1;
        self.speed = (BASE_SPEED * (1.0 + 0.08 * (self.level as f32 - 1.0))).min(1500.0);
        self.bricks = levels::generate(&mut self.rng);
        self.accum = 0.0;
        self.reset_ball();
        self.phase = Phase::Ready;
    }

    fn reset_ball(&mut self) {
        self.ball.x = self.paddle_x + PADDLE_W * 0.5;
        self.ball.y = PADDLE_Y - BALL * 0.5;
        self.ball.vx = 0.0;
        self.ball.vy = 0.0;
    }

    fn stick_ball(&mut self) {
        self.ball.x = self.paddle_x + PADDLE_W * 0.5;
        self.ball.y = PADDLE_Y - BALL * 0.5;
    }

    fn step(&mut self, dt: f32) {
        let half = BALL * 0.5;

        self.ball.x += self.ball.vx * dt;
        self.ball.y += self.ball.vy * dt;

        if self.ball.x - half < PLAY_LEFT {
            self.ball.x = PLAY_LEFT + half;
            self.ball.vx = self.ball.vx.abs();
        }
        if self.ball.x + half > PLAY_RIGHT {
            self.ball.x = PLAY_RIGHT - half;
            self.ball.vx = -self.ball.vx.abs();
        }
        if self.ball.y - half < 0.0 {
            self.ball.y = half;
            self.ball.vy = self.ball.vy.abs();
        }

        // Rebote en la pala.
        let px = self.paddle_x;
        if self.ball.vy > 0.0
            && self.ball.y + half >= PADDLE_Y
            && self.ball.y - half <= PADDLE_Y + PADDLE_H
            && self.ball.x + half >= px
            && self.ball.x - half <= px + PADDLE_W
        {
            self.ball.y = PADDLE_Y - half;
            let rel = ((self.ball.x - (px + PADDLE_W * 0.5)) / (PADDLE_W * 0.5)).clamp(-1.0, 1.0);
            let angle = rel * 1.05;
            self.speed = (self.speed + 3.0).min(MAX_SPEED);
            self.ball.vx = angle.sin() * self.speed;
            self.ball.vy = -angle.cos() * self.speed;
        }

        // Hasta 3 ladrillos por subpaso (esquinas).
        for _ in 0..3 {
            if !self.hit_brick() {
                break;
            }
        }

        if self.bricks.iter().all(|b| !b.alive) {
            self.phase = Phase::LevelClear(1.2);
            return;
        }

        if self.ball.y - half > CANVAS_H {
            self.lose_life();
        }
    }

    fn hit_brick(&mut self) -> bool {
        let half = BALL * 0.5;
        let mut hit: Option<(usize, f32, f32)> = None;

        for (i, b) in self.bricks.iter().enumerate() {
            if !b.alive {
                continue;
            }
            let dx = (self.ball.x - (b.x + b.w * 0.5)).abs();
            let dy = (self.ball.y - (b.y + b.h * 0.5)).abs();
            let ox = half + b.w * 0.5 - dx;
            let oy = half + b.h * 0.5 - dy;
            if ox > 0.0 && oy > 0.0 {
                hit = Some((i, ox, oy));
                break;
            }
        }

        let Some((i, ox, oy)) = hit else {
            return false;
        };

        let bx = self.bricks[i].x + self.bricks[i].w * 0.5;
        let by = self.bricks[i].y + self.bricks[i].h * 0.5;

        if ox < oy {
            if self.ball.x < bx {
                self.ball.x -= ox;
            } else {
                self.ball.x += ox;
            }
            self.ball.vx = -self.ball.vx;
        } else {
            if self.ball.y < by {
                self.ball.y -= oy;
            } else {
                self.ball.y += oy;
            }
            self.ball.vy = -self.ball.vy;
        }

        self.bricks[i].alive = false;
        self.score = (self.score + self.bricks[i].points).min(99_999);
        self.speed = (self.speed + 2.0).min(MAX_SPEED);
        self.rescale();
        true
    }

    fn rescale(&mut self) {
        let mag = (self.ball.vx * self.ball.vx + self.ball.vy * self.ball.vy).sqrt();
        if mag > 0.0001 {
            let s = self.speed / mag;
            self.ball.vx *= s;
            self.ball.vy *= s;
        }
    }

    fn lose_life(&mut self) {
        self.lives = self.lives.saturating_sub(1);
        self.phase = Phase::LifeLost(0.8);
    }

    fn ball_visible(&self) -> bool {
        matches!(self.phase, Phase::Ready | Phase::Playing)
    }

    pub fn draw(&self, r: &mut Renderer) {
        // Pasada de glow.
        for b in &self.bricks {
            if b.alive {
                glow(r, b.x, b.y, b.w, b.h, b.color, true);
            }
        }
        glow(r, self.paddle_x, PADDLE_Y, PADDLE_W, PADDLE_H, GREEN, true);
        if self.ball_visible() {
            let half = BALL * 0.5;
            glow(
                r,
                self.ball.x - half,
                self.ball.y - half,
                BALL,
                BALL,
                WHITE,
                false,
            );
        }

        // Pasada sólida.
        for b in &self.bricks {
            if b.alive {
                r.rect(b.x, b.y, b.w, b.h, b.color);
            }
        }
        self.draw_paddle(r);
        if self.ball_visible() {
            let half = BALL * 0.5;
            r.rect(self.ball.x - half, self.ball.y - half, BALL, BALL, WHITE);
        }

        self.draw_hud(r);
        self.draw_overlay(r);
    }

    fn draw_paddle(&self, r: &mut Renderer) {
        let x = self.paddle_x;
        r.rect(x, PADDLE_Y, PADDLE_W, PADDLE_H, GREEN);

        // Muesca en forma de rombo
        let cx = x + PADDLE_W * 0.5;
        let cy = PADDLE_Y + PADDLE_H * 0.5;
        let nw = 5.0;
        let nh = 11.0;
        r.tri(cx - nw, cy, cx, cy - nh, cx + nw, cy, BG);
        r.tri(cx - nw, cy, cx + nw, cy, cx, cy + nh, BG);
    }

    fn draw_hud(&self, r: &mut Renderer) {
        let score = format!("{:05}", self.score.min(99_999));
        let scale = 3.0;
        let w = font::text_width(&score, scale);
        font::draw_text(r, &score, PLAY_RIGHT - w, 7.0, scale, GRAY);

        for i in 0..self.lives.min(5) {
            r.rect(PLAY_LEFT + i as f32 * 20.0, 11.0, 12.0, 12.0, GREEN);
        }
    }

    fn draw_overlay(&self, r: &mut Renderer) {
        let cx = (PLAY_LEFT + PLAY_RIGHT) * 0.5;

        if self.paused {
            font::draw_text_centered(r, "PAUSA", cx, 750.0, 6.0, WHITE);
            font::draw_text_centered(r, "PULSA P", cx, 840.0, 4.0, GRAY);
            return;
        }

        match self.phase {
            Phase::Ready => {
                font::draw_text_centered(r, &format!("NIVEL {}", self.level), cx, 740.0, 4.0, GRAY);
                let blink = 0.6 + 0.4 * (self.time * 2.6).sin();
                font::draw_text_centered(
                    r,
                    "PULSA ESPACIO",
                    cx,
                    812.0,
                    4.0,
                    with_alpha(WHITE, blink),
                );
            }
            Phase::LevelClear(_) => {
                font::draw_text_centered(r, "NIVEL COMPLETADO", cx, 790.0, 4.0, GREEN);
            }
            Phase::GameOver => {
                font::draw_text_centered(r, "FIN DEL JUEGO", cx, 700.0, 5.0, WHITE);
                font::draw_text_centered(
                    r,
                    &format!("PUNTOS {:05}", self.score.min(99_999)),
                    cx,
                    795.0,
                    4.0,
                    GRAY,
                );
                let blink = 0.6 + 0.4 * (self.time * 2.6).sin();
                font::draw_text_centered(
                    r,
                    "PULSA ESPACIO",
                    cx,
                    870.0,
                    4.0,
                    with_alpha(WHITE, blink),
                );
            }
            Phase::Playing | Phase::LifeLost(_) => {}
        }
    }
}

fn glow(r: &mut Renderer, x: f32, y: f32, w: f32, h: f32, color: [f32; 4], big: bool) {
    let (spread, a1, a2, a3) = if big {
        (10.0, 0.020, 0.032, 0.045)
    } else {
        (4.0, 0.030, 0.040, 0.050)
    };

    r.rect(
        x - spread,
        y - spread,
        w + spread * 2.0,
        h + spread * 2.0,
        with_alpha(color, a1),
    );
    r.rect(
        x - spread * 0.5,
        y - spread * 0.5,
        w + spread,
        h + spread,
        with_alpha(color, a2),
    );
    r.rect(x - 2.0, y - 2.0, w + 4.0, h + 4.0, with_alpha(color, a3));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ready_game() -> Game {
        Game::new(7, true)
    }

    #[test]
    fn paddle_stays_inside_playfield() {
        let mut game = ready_game();
        game.set_pointer(-10_000.0, 0.0);
        for _ in 0..600 {
            game.update(1.0 / 60.0);
            assert!(game.paddle_x >= PLAY_LEFT - 0.01);
            assert!(game.paddle_x <= PLAY_RIGHT - PADDLE_W + 0.01);
        }
        game.set_pointer(10_000.0, 0.0);
        for _ in 0..600 {
            game.update(1.0 / 60.0);
            assert!(game.paddle_x >= PLAY_LEFT - 0.01);
            assert!(game.paddle_x <= PLAY_RIGHT - PADDLE_W + 0.01);
        }
    }

    #[test]
    fn ball_bounces_off_side_walls() {
        let mut game = ready_game();
        game.phase = Phase::Playing;
        game.ball.x = PLAY_LEFT + BALL * 0.5 + 1.0;
        game.ball.y = 800.0;
        game.ball.vx = -1000.0;
        game.ball.vy = 0.0;
        game.speed = 1000.0;
        game.step(0.01);
        assert!(game.ball.vx > 0.0, "no rebotó en el muro izquierdo");
        assert!(game.ball.x >= PLAY_LEFT + BALL * 0.5 - 0.01);

        game.ball.x = PLAY_RIGHT - BALL * 0.5 - 1.0;
        game.ball.vx = 1000.0;
        game.step(0.01);
        assert!(game.ball.vx < 0.0, "no rebotó en el muro derecho");
        assert!(game.ball.x <= PLAY_RIGHT - BALL * 0.5 + 0.01);
    }

    #[test]
    fn hitting_a_brick_scores_and_removes_it() {
        let mut game = ready_game();
        game.phase = Phase::Playing;
        let brick = game.bricks[0].clone();
        game.ball.x = brick.x + brick.w * 0.5;
        game.ball.y = brick.y - BALL * 0.5 - 1.0;
        game.ball.vx = 0.0;
        game.ball.vy = 1000.0;
        game.speed = 1000.0;
        game.step(0.002);

        assert!(!game.bricks[0].alive, "el ladrillo debería haberse roto");
        assert_eq!(game.score, brick.points);
        assert!(game.ball.vy < 0.0, "la bola debería rebotar hacia arriba");
    }

    #[test]
    fn losing_the_last_life_ends_the_game() {
        let mut game = ready_game();
        game.lives = 1;
        game.phase = Phase::Playing;
        game.ball.y = CANVAS_H + BALL;
        game.ball.vy = 1000.0;
        game.step(0.001);
        assert_eq!(game.lives, 0);
        assert!(matches!(game.phase, Phase::LifeLost(_)));

        game.update(2.0);
        assert_eq!(game.phase, Phase::GameOver);
    }

    #[test]
    fn clearing_the_wall_advances_to_the_next_level() {
        let mut game = ready_game();
        game.phase = Phase::Playing;
        for b in game.bricks.iter_mut().skip(1) {
            b.alive = false;
        }
        let brick = game.bricks[0].clone();
        game.ball.x = brick.x + brick.w * 0.5;
        game.ball.y = brick.y + brick.h + BALL * 0.5 + 1.0;
        game.ball.vx = 0.0;
        game.ball.vy = -1000.0;
        game.speed = 1000.0;
        game.step(0.01);
        assert!(matches!(game.phase, Phase::LevelClear(_)));

        game.update(2.0);
        assert_eq!(game.level, 2);
        assert_eq!(game.phase, Phase::Ready);
        assert!(game.bricks.iter().any(|b| b.alive));
        assert!(game.speed > BASE_SPEED);
    }

    #[test]
    fn long_rally_keeps_ball_inside_the_playfield() {
        let mut game = Game::new(99, false);
        game.phase = Phase::Playing;
        game.ball.x = (PLAY_LEFT + PLAY_RIGHT) * 0.5;
        game.ball.y = 900.0;
        game.ball.vx = 650.0;
        game.ball.vy = -820.0;
        game.speed = (game.ball.vx * game.ball.vx + game.ball.vy * game.ball.vy).sqrt();

        for _ in 0..20_000 {
            game.paddle_x = (game.ball.x - PADDLE_W * 0.5).clamp(PLAY_LEFT, PLAY_RIGHT - PADDLE_W);
            game.step(PHYS_DT);

            assert!(game.ball.x.is_finite() && game.ball.y.is_finite());
            assert!(game.ball.x >= PLAY_LEFT + BALL * 0.5 - 0.01);
            assert!(game.ball.x <= PLAY_RIGHT - BALL * 0.5 + 0.01);
            assert!(game.ball.y >= BALL * 0.5 - 0.01);
            assert!(game.score <= 99_999);

            if !matches!(game.phase, Phase::Playing) {
                break;
            }
        }
    }

    #[test]
    fn pause_freezes_the_ball() {
        let mut game = ready_game();
        game.on_space();
        assert_eq!(game.phase, Phase::Playing);
        game.toggle_pause();
        assert!(game.paused);
        let before = (game.ball.x, game.ball.y);
        game.update(0.5);
        assert_eq!((game.ball.x, game.ball.y), before);
        game.on_space();
        assert!(!game.paused);
    }
}
