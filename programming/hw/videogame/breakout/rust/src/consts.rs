// Dimensiones del lienzo lógico
pub const CANVAS_W: f32 = 1878.0;
pub const CANVAS_H: f32 = 1493.0;

// Campo de juego: el muro ocupa exactamente esta anchura
pub const PLAY_LEFT: f32 = 15.0;
pub const PLAY_RIGHT: f32 = 1814.0;

// Muro de ladrillos
pub const WALL_TOP: f32 = 38.0;
pub const COLS: usize = 10;
pub const ROWS: usize = 5;
pub const GAP_X: f32 = 13.0;
pub const GAP_Y: f32 = 13.5;
pub const BRICK_H: f32 = 56.0;
pub const BRICK_W: f32 = (PLAY_RIGHT - PLAY_LEFT - GAP_X * 9.0) / 10.0;
pub const ROW_PITCH: f32 = BRICK_H + GAP_Y;

// Pala y bola
pub const PADDLE_W: f32 = 278.0;
pub const PADDLE_H: f32 = 31.0;
pub const PADDLE_Y: f32 = 1431.0;
pub const BALL: f32 = 15.0;

// Paleta de colores
pub const BG: [f32; 4] = [0.0, 2.0 / 255.0, 0.0, 1.0];
pub const GREEN: [f32; 4] = [0.0, 1.0, 6.0 / 255.0, 1.0];
pub const WHITE: [f32; 4] = [1.0, 1.0, 1.0, 1.0];
pub const GRAY: [f32; 4] = [116.0 / 255.0, 116.0 / 255.0, 116.0 / 255.0, 1.0];

pub fn with_alpha(color: [f32; 4], alpha: f32) -> [f32; 4] {
    [color[0], color[1], color[2], alpha]
}
