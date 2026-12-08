use crate::consts::{
    BRICK_H, BRICK_W, COLS, GAP_X, GRAY, GREEN, PLAY_LEFT, ROWS, ROW_PITCH, WALL_TOP, WHITE,
};

#[derive(Clone, Debug)]
pub struct Brick {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub color: [f32; 4],
    pub points: u32,
    pub alive: bool,
}

/// Generador xorshift64
pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        let mut state = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xDEAD_BEEF_CAFE_BABE;
        if state == 0 {
            state = 1;
        }
        Self { state }
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }

    pub fn next_f32(&mut self) -> f32 {
        ((self.next_u64() >> 40) as f32) / ((1u64 << 24) as f32)
    }

    pub fn chance(&mut self, probability: f32) -> bool {
        self.next_f32() < probability
    }

    pub fn below(&mut self, n: usize) -> usize {
        if n == 0 {
            0
        } else {
            (self.next_u64() % n as u64) as usize
        }
    }
}

const CENTER_OUT: [usize; COLS] = [4, 5, 3, 6, 2, 7, 1, 8, 0, 9];

fn ensure_min(row: &mut [bool; COLS], min: usize) {
    let mut count = row.iter().filter(|&&on| on).count();
    for &c in CENTER_OUT.iter() {
        if count >= min {
            break;
        }
        if !row[c] {
            row[c] = true;
            count += 1;
        }
    }
}

fn make_bricks(mask: &[[bool; COLS]; ROWS]) -> Vec<Brick> {
    let mut bricks = Vec::new();
    for (row, mask_row) in mask.iter().enumerate() {
        for (col, &alive) in mask_row.iter().enumerate() {
            if !alive {
                continue;
            }
            let (color, points) = if row <= 1 {
                (GREEN, 30)
            } else if row <= 3 {
                (WHITE, 20)
            } else {
                (GRAY, 10)
            };
            bricks.push(Brick {
                x: PLAY_LEFT + col as f32 * (BRICK_W + GAP_X),
                y: WALL_TOP + row as f32 * ROW_PITCH,
                w: BRICK_W,
                h: BRICK_H,
                color,
                points,
                alive: true,
            });
        }
    }
    bricks
}

/// Muro exacto de la imagen de referencia
pub fn reference() -> Vec<Brick> {
    let mask: [[bool; COLS]; ROWS] = [
        [
            true, false, true, false, true, false, true, false, true, false,
        ],
        [true; COLS],
        [true; COLS],
        [false, true, true, true, true, true, true, true, true, false],
        [false, true, true, true, true, true, true, true, true, false],
    ];
    make_bricks(&mask)
}

/// Muro procedural
pub fn generate(rng: &mut Rng) -> Vec<Brick> {
    let mut mask: [[bool; 10]; 5] = [[false; COLS]; ROWS];

    // Fila superior
    let parity = rng.below(2);
    for (col, cell) in mask[0].iter_mut().enumerate() {
        *cell = col % 2 == parity;
    }
    if rng.chance(0.7) {
        let col = rng.below(COLS);
        mask[0][col] = !mask[0][col];
    }

    // Filas centrales simétricas
    let densities = [0.96, 0.93, 0.86, 0.82];
    for row in 1..ROWS {
        for col in 0..COLS / 2 {
            let on = rng.chance(densities[row - 1]);
            mask[row][col] = on;
            mask[row][COLS - 1 - col] = on;
        }

        let max_inset = match row {
            3 => 2,
            4 => 3,
            _ => 0,
        };
        if max_inset > 0 {
            let inset = rng.below(max_inset + 1);
            for col in 0..inset.min(COLS / 2) {
                mask[row][col] = false;
                mask[row][COLS - 1 - col] = false;
            }
        }
    }

    let minimum = [3, 8, 7, 5, 4];
    for row in 0..ROWS {
        ensure_min(&mut mask[row], minimum[row]);
    }

    make_bricks(&mask)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::consts::{CANVAS_W, PLAY_RIGHT};

    fn row_of(b: &Brick) -> usize {
        ((b.y - WALL_TOP) / ROW_PITCH).round() as usize
    }

    #[test]
    fn reference_layout_matches_image() {
        let bricks = reference();
        assert_eq!(bricks.len(), 41);
        let mut per_row = [0usize; ROWS];
        for b in &bricks {
            per_row[row_of(b)] += 1;
            assert!(b.x >= PLAY_LEFT - 0.01);
            assert!(b.x + b.w <= PLAY_RIGHT + 0.01);
            assert!(b.y >= WALL_TOP);
        }
        assert_eq!(per_row, [5, 10, 10, 8, 8]);
    }

    #[test]
    fn procedural_levels_stay_in_bounds() {
        for seed in 1..=200u64 {
            let mut rng = Rng::new(seed);
            let bricks = generate(&mut rng);
            assert!(
                (28..=50).contains(&bricks.len()),
                "seed {seed} generó {} ladrillos",
                bricks.len()
            );

            for b in &bricks {
                assert!(b.x >= PLAY_LEFT - 0.01);
                assert!(b.x + b.w <= PLAY_RIGHT + 0.01);
                assert!(b.x < CANVAS_W);
                let row = row_of(b);
                assert!(row < ROWS);
                let (color, points) = if row <= 1 {
                    (GREEN, 30)
                } else if row <= 3 {
                    (WHITE, 20)
                } else {
                    (GRAY, 10)
                };
                assert_eq!(b.color, color);
                assert_eq!(b.points, points);
            }

            for row in 0..ROWS {
                let count = bricks.iter().filter(|b| row_of(b) == row).count();
                assert!(count > 0, "seed {seed} fila {row} vacía");
            }
        }
    }

    #[test]
    fn identical_seed_produces_identical_level() {
        let a = generate(&mut Rng::new(42));
        let b = generate(&mut Rng::new(42));
        let signature = |v: &[Brick]| {
            v.iter()
                .map(|b| (b.x.to_bits(), b.y.to_bits(), b.alive))
                .collect::<Vec<_>>()
        };
        assert_eq!(signature(&a), signature(&b));
        assert_eq!(a.len(), b.len());
    }
}
