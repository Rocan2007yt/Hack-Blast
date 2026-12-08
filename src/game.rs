//! Lógica pura de Hack Blast (sin depender de macroquad, salvo nada).
//! Tablero 8x8, bandeja de 3 piezas, limpieza de filas/columnas,
//! puntuación 10 por bloque, 100/300/600 por 1/2/3 líneas, combos x2/x3.

pub const SIZE: usize = 8;

/// Generador pseudoaleatorio xorshift64*, suficiente para repartir piezas
/// y determinista cuando se siembra (modo Reto diario).
#[derive(Clone)]
pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self {
            state: if seed == 0 { 0x9E3779B97F4A7C15 } else { seed },
        }
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        x.wrapping_mul(0x2545F4914F6CDD1D)
    }

    pub fn range(&mut self, n: usize) -> usize {
        (self.next_u64() % n as u64) as usize
    }
}

/// Semilla del día: días completos desde la época Unix (UTC).
/// Todos los jugadores con la misma fecha obtienen la misma secuencia.
pub fn daily_seed() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    (secs / 86_400).max(1)
}

/// Una pieza: celdas relativas (fila, columna) y color 0..5.
#[derive(Clone, Copy, Debug)]
pub struct Piece {
    pub cells: [(i32, i32); 9],
    pub len: usize,
    pub color: usize,
}

impl Piece {
    pub fn width(&self) -> i32 {
        self.cells[..self.len].iter().map(|c| c.1).max().unwrap_or(0) + 1
    }
    pub fn height(&self) -> i32 {
        self.cells[..self.len].iter().map(|c| c.0).max().unwrap_or(0) + 1
    }
}

const SHAPES: &[&[(i32, i32)]] = &[
    &[(0, 0)],
    &[(0, 0), (0, 1)],
    &[(0, 0), (1, 0)],
    &[(0, 0), (0, 1), (0, 2)],
    &[(0, 0), (1, 0), (2, 0)],
    &[(0, 0), (0, 1), (0, 2), (0, 3)],
    &[(0, 0), (1, 0), (2, 0), (3, 0)],
    &[(0, 0), (0, 1), (0, 2), (0, 3), (0, 4)],
    &[(0, 0), (1, 0), (2, 0), (3, 0), (4, 0)],
    &[(0, 0), (0, 1), (1, 0), (1, 1)],
    &[(0, 0), (0, 1), (0, 2), (1, 0), (1, 1), (1, 2), (2, 0), (2, 1), (2, 2)],
    &[(0, 0), (0, 1), (1, 0)],
    &[(0, 0), (0, 1), (1, 1)],
    &[(0, 0), (1, 0), (1, 1)],
    &[(0, 1), (1, 0), (1, 1)],
    &[(0, 0), (0, 1), (0, 2), (1, 1)],
    &[(0, 1), (1, 0), (1, 1), (1, 2)],
    &[(0, 0), (1, 0), (1, 1), (2, 0)],
    &[(0, 1), (1, 1), (2, 0), (2, 1)],
    &[(0, 0), (0, 1), (1, 0), (1, 1), (2, 0)],
    &[(0, 0), (0, 1), (0, 2), (1, 0)],
    &[(0, 2), (1, 0), (1, 1), (1, 2)],
    &[(0, 0), (1, 0), (2, 0), (2, 1)],
    &[(0, 1), (1, 1), (2, 1), (2, 0)],
    &[(0, 0), (0, 1), (0, 2), (0, 3), (1, 0)],
];

pub fn random_piece(rng: &mut Rng) -> Piece {
    let shape = SHAPES[rng.range(SHAPES.len())];
    let mut cells = [(0, 0); 9];
    let len = shape.len();
    cells[..len].copy_from_slice(shape);
    Piece {
        cells,
        len,
        color: rng.range(6),
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Classic,
    Daily,
    Timed,
}

impl Mode {
    pub fn label(&self) -> &'static str {
        match self {
            Mode::Classic => "CLASICO",
            Mode::Daily => "RETO DIARIO",
            Mode::Timed => "CONTRARRELOJ 2 MIN",
        }
    }
}

pub struct Game {
    /// 0 = vacío, 1..6 = color+1.
    pub board: [[u8; SIZE]; SIZE],
    pub tray: [Option<Piece>; 3],
    pub score: u32,
    pub best: u32,
    pub combo: u32,
    pub mode: Mode,
    pub time_left: f32,
    pub over: bool,
    pub new_best: bool,
    pub rng: Rng,
    /// Segundos que queda visible el mensaje de combo.
    pub combo_msg_timer: f32,
    pub last_combo_mult: u32,
}

impl Game {
    pub fn new(mode: Mode, best: u32) -> Self {
        let seed = match mode {
            Mode::Daily => daily_seed(),
            _ => {
                let nanos = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_nanos() as u64)
                    .unwrap_or(0x12345678);
                nanos ^ 0xA0761D6478BD642F
            }
        };
        let mut g = Self {
            board: [[0; SIZE]; SIZE],
            tray: [None, None, None],
            score: 0,
            best,
            combo: 0,
            mode,
            time_left: if mode == Mode::Timed { 120.0 } else { 0.0 },
            over: false,
            new_best: false,
            rng: Rng::new(seed),
            combo_msg_timer: 0.0,
            last_combo_mult: 1,
        };
        g.refill();
        g
    }

    pub fn refill(&mut self) {
        for slot in self.tray.iter_mut() {
            *slot = Some(random_piece(&mut self.rng));
        }
    }

    pub fn can_place(&self, piece: &Piece, row: i32, col: i32) -> bool {
        if row < 0 || col < 0 {
            return false;
        }
        for &(dr, dc) in &piece.cells[..piece.len] {
            let r = row + dr;
            let c = col + dc;
            if r < 0 || c < 0 || r >= SIZE as i32 || c >= SIZE as i32 {
                return false;
            }
            if self.board[r as usize][c as usize] != 0 {
                return false;
            }
        }
        true
    }

    /// Coloca la pieza. Devuelve (líneas limpiadas, puntos ganados).
    /// Actualiza combo, puntuación y récord (en memoria; el archivo
    /// se guarda desde main cuando cambia `best`).
    pub fn place(&mut self, tray_idx: usize, row: i32, col: i32) -> Option<(usize, u32)> {
        let piece = self.tray[tray_idx]?;
        if !self.can_place(&piece, row, col) {
            return None;
        }
        for &(dr, dc) in &piece.cells[..piece.len] {
            self.board[(row + dr) as usize][(col + dc) as usize] = (piece.color + 1) as u8;
        }
        self.tray[tray_idx] = None;

        let mut points = (piece.len as u32) * 10;
        let lines = self.clear_lines();
        if lines > 0 {
            self.combo += 1;
            let mult = self.combo.min(3);
            self.last_combo_mult = mult;
            self.combo_msg_timer = 1.2;
            let base = match lines {
                1 => 100,
                2 => 300,
                _ => 600,
            };
            points += base * mult;
        } else {
            self.combo = 0;
            self.last_combo_mult = 1;
        }
        self.score += points;
        if self.score > self.best {
            self.best = self.score;
            self.new_best = true;
        }

        if self.tray.iter().all(|t| t.is_none()) {
            self.refill();
        }
        if !self.any_fit() {
            self.over = true;
        }
        Some((lines, points))
    }

    fn clear_lines(&mut self) -> usize {
        let mut full_rows = Vec::new();
        let mut full_cols = Vec::new();
        for r in 0..SIZE {
            if self.board[r].iter().all(|&v| v != 0) {
                full_rows.push(r);
            }
        }
        for c in 0..SIZE {
            if (0..SIZE).all(|r| self.board[r][c] != 0) {
                full_cols.push(c);
            }
        }
        let lines = full_rows.len() + full_cols.len();
        for r in full_rows {
            for c in 0..SIZE {
                self.board[r][c] = 0;
            }
        }
        for c in full_cols {
            for r in 0..SIZE {
                self.board[r][c] = 0;
            }
        }
        lines
    }

    pub fn piece_fits(&self, piece: &Piece) -> bool {
        for r in 0..SIZE as i32 {
            for c in 0..SIZE as i32 {
                if self.can_place(piece, r, c) {
                    return true;
                }
            }
        }
        false
    }

    pub fn any_fit(&self) -> bool {
        self.tray.iter().flatten().any(|p| self.piece_fits(p))
    }

    /// Mejor colocación válida para una pieza cerca de la celda apuntada.
    /// Primero busca una colocación que cubra la celda apuntada; si no
    /// hay ninguna, la válida más cercana dentro de `radius` celdas
    /// (distancia entre el centro de la pieza y la celda apuntada).
    /// Esto es el "imantado": no hay que acertar la casilla exacta.
    pub fn best_placement(
        &self,
        piece: &Piece,
        target_row: f32,
        target_col: f32,
        radius: f32,
    ) -> Option<(i32, i32)> {
        let mut best: Option<(i32, i32, f32)> = None;
        // Colocaciones que cubren la celda apuntada (ancla en la celda).
        for r in 0..SIZE as i32 {
            for c in 0..SIZE as i32 {
                if !self.can_place(piece, r, c) {
                    continue;
                }
                // Centro de la pieza en coordenadas de celda.
                let cr = r as f32 + (piece.height() as f32 - 1.0) / 2.0;
                let cc = c as f32 + (piece.width() as f32 - 1.0) / 2.0;
                let d = ((cr - target_row).powi(2) + (cc - target_col).powi(2)).sqrt();
                // Bonus grande si la pieza cubre la celda apuntada.
                let covers = piece.cells[..piece.len].iter().any(|&(dr, dc)| {
                    (r + dr) as f32 == target_row.floor() && (c + dc) as f32 == target_col.floor()
                });
                let score = if covers { d - 100.0 } else { d };
                if d <= radius || covers {
                    if best.map(|(_, _, s)| score < s).unwrap_or(true) {
                        best = Some((r, c, score));
                    }
                }
            }
        }
        best.map(|(r, c, _)| (r, c))
    }
}

/// Carga el récord desde `best.txt` (0 si no existe o no se puede leer).
pub fn load_best() -> u32 {
    std::fs::read_to_string("best.txt")
        .ok()
        .and_then(|s| s.trim().parse::<u32>().ok())
        .unwrap_or(0)
}

/// Guarda el récord en `best.txt`. En Android es el almacenamiento
/// interno de la app (directorio de trabajo de la app).
pub fn save_best(best: u32) {
    let _ = std::fs::write("best.txt", best.to_string());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn place_and_clear_row() {
        let mut g = Game::new(Mode::Classic, 0);
        // Llenar la fila 0 salvo una celda y colocar un 1x1 ahí.
        for c in 1..SIZE {
            g.board[0][c] = 1;
        }
        g.tray[0] = Some(Piece {
            cells: [
                (0, 0),
                (0, 0),
                (0, 0),
                (0, 0),
                (0, 0),
                (0, 0),
                (0, 0),
                (0, 0),
                (0, 0),
            ],
            len: 1,
            color: 0,
        });
        let r = g.place(0, 0, 0);
        assert!(r.is_some());
        assert_eq!(g.board[0], [0; SIZE]);
        // 10 por bloque + 100 por línea = 110
        assert_eq!(g.score, 110);
    }

    #[test]
    fn daily_seed_is_stable_within_a_day() {
        assert_eq!(daily_seed(), daily_seed());
    }

    #[test]
    fn best_placement_snaps_to_nearest() {
        let g = Game::new(Mode::Classic, 0);
        let piece = Piece {
            cells: [
                (0, 0),
                (0, 1),
                (0, 0),
                (0, 0),
                (0, 0),
                (0, 0),
                (0, 0),
                (0, 0),
                (0, 0),
            ],
            len: 2,
            color: 0,
        };
        // Apuntando cerca de (0, 0) con radio amplio debe encontrar (0,0).
        assert_eq!(g.best_placement(&piece, 0.2, 0.2, 3.0), Some((0, 0)));
    }
}
