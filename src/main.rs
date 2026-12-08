//! Hack Blast — interfaz con macroquad.
//! Arrastre con ratón y táctil, vista previa, imantado al hueco válido
//! más cercano y alternativa tocar pieza + tocar tablero.

use macroquad::prelude::*;

mod game;
use game::{Game, Mode, Piece};

const BG: Color = Color::new(0.04, 0.04, 0.08, 1.0);
const BOARD_BG: Color = Color::new(0.09, 0.09, 0.17, 1.0);
const CELL_EMPTY: Color = Color::new(0.14, 0.14, 0.24, 1.0);
const LIME: Color = Color::new(0.55, 1.0, 0.10, 1.0);
const PURPLE: Color = Color::new(0.65, 0.30, 1.0, 1.0);
const WHITE: Color = Color::new(1.0, 1.0, 1.0, 1.0);
const MUTED: Color = Color::new(0.65, 0.65, 0.75, 1.0);

const PALETTE: [Color; 6] = [
    Color::new(0.55, 1.0, 0.10, 1.0), // verde lima
    Color::new(0.65, 0.30, 1.0, 1.0), // morado
    Color::new(0.10, 0.85, 1.0, 1.0), // cian
    Color::new(1.0, 0.30, 0.65, 1.0), // rosa
    Color::new(1.0, 0.85, 0.10, 1.0), // amarillo
    Color::new(1.0, 0.50, 0.10, 1.0), // naranja
];

fn window_conf() -> Conf {
    Conf {
        window_title: "Hack Blast".to_string(),
        window_width: 480,
        window_height: 800,
        window_resizable: true,
        high_dpi: true,
        ..Default::default()
    }
}

struct Layout {
    board_x: f32,
    board_y: f32,
    board: f32,
    cell: f32,
    tray_y: f32,
    tray_h: f32,
}

fn compute_layout() -> Layout {
    let w = screen_width();
    let h = screen_height();
    let board = w.min(h * 0.60).min(520.0) * 0.94;
    let board_x = (w - board) / 2.0;
    let board_y = 118.0;
    Layout {
        board_x,
        board_y,
        board,
        cell: board / 8.0,
        tray_y: board_y + board + 18.0,
        tray_h: 120.0,
    }
}

fn draw_text_centered(text: &str, y: f32, size: u16, color: Color) {
    let dims = measure_text(text, None, size, 1.0);
    draw_text(text, (screen_width() - dims.width) / 2.0, y, size as f32, color);
}

fn draw_piece_cells(
    piece: &Piece,
    origin_x: f32,
    origin_y: f32,
    cell: f32,
    alpha: f32,
) {
    let color = PALETTE[piece.color];
    for &(dr, dc) in &piece.cells[..piece.len] {
        let x = origin_x + dc as f32 * cell;
        let y = origin_y + dr as f32 * cell;
        let mut c = color;
        c.a = alpha;
        draw_rectangle(x + 1.5, y + 1.5, cell - 3.0, cell - 3.0, c);
        let mut hi = WHITE;
        hi.a = alpha * 0.25;
        draw_rectangle(x + 3.0, y + 3.0, cell - 6.0, (cell - 6.0) * 0.35, hi);
    }
}

fn rect_contains(r: Rect, x: f32, y: f32) -> bool {
    x >= r.x && x <= r.x + r.w && y >= r.y && y <= r.y + r.h
}

fn draw_button(r: Rect, label: &str, bg: Color, size: u16) -> bool {
    let (mx, my) = mouse_position();
    let hover = rect_contains(r, mx, my);
    let bg = if hover {
        Color::new(bg.r * 1.15, bg.g * 1.15, bg.b * 1.15, 1.0)
    } else {
        bg
    };
    draw_rectangle(r.x, r.y, r.w, r.h, bg);
    draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, LIME);
    let dims = measure_text(label, None, size, 1.0);
    draw_text(
        label,
        r.x + (r.w - dims.width) / 2.0,
        r.y + r.h / 2.0 + size as f32 * 0.35,
        size as f32,
        Color::new(0.05, 0.05, 0.08, 1.0),
    );
    hover
}

struct Drag {
    idx: usize,
    start: Vec2,
    last: Vec2,
    moved: bool,
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut best = game::load_best();
    let mut screen_menu = true;
    let mut game: Option<Game> = None;
    let mut selected: Option<usize> = None;
    let mut drag: Option<Drag> = None;
    let mut board_tap: Option<Vec2> = None;

    // Rects de la frame anterior (para la detección de toques).
    let mut tray_rects: [Rect; 3] = [Rect::new(0.0, 0.0, 0.0, 0.0); 3];
    let mut menu_btns: [(Rect, Mode); 3] = [
        (Rect::new(0.0, 0.0, 0.0, 0.0), Mode::Classic),
        (Rect::new(0.0, 0.0, 0.0, 0.0), Mode::Daily),
        (Rect::new(0.0, 0.0, 0.0, 0.0), Mode::Timed),
    ];
    let mut again_rect = Rect::new(0.0, 0.0, 0.0, 0.0);
    let mut menu_rect = Rect::new(0.0, 0.0, 0.0, 0.0);

    loop {
        let layout = compute_layout();
        let (mx, my) = mouse_position();

        // ---------- Entrada ----------
        if is_mouse_button_pressed(MouseButton::Left) {
            let pos = vec2(mx, my);
            if screen_menu {
                for (r, mode) in menu_btns.iter() {
                    if rect_contains(*r, mx, my) {
                        let mut g = Game::new(*mode, best);
                        g.best = best;
                        game = Some(g);
                        screen_menu = false;
                        selected = None;
                        drag = None;
                    }
                }
            } else if let Some(g) = game.as_mut() {
                if g.over {
                    if rect_contains(again_rect, mx, my) {
                        // "Jugar otra vez": partida nueva de verdad,
                        // el récord se conserva (best no se toca).
                        let mode = g.mode;
                        *g = Game::new(mode, best);
                    } else if rect_contains(menu_rect, mx, my) {
                        screen_menu = true;
                        game = None;
                        selected = None;
                    }
                } else {
                    // ¿Tocó una pieza de la bandeja?
                    let mut hit: Option<usize> = None;
                    for (i, r) in tray_rects.iter().enumerate() {
                        if rect_contains(*r, mx, my) && g.tray[i].is_some() {
                            hit = Some(i);
                        }
                    }
                    if let Some(i) = hit {
                        drag = Some(Drag {
                            idx: i,
                            start: pos,
                            last: pos,
                            moved: false,
                        });
                    } else if selected.is_some()
                        && mx >= layout.board_x
                        && mx <= layout.board_x + layout.board
                        && my >= layout.board_y
                        && my <= layout.board_y + layout.board
                    {
                        board_tap = Some(pos);
                    } else {
                        selected = None;
                    }
                }
            }
        }

        if is_mouse_button_down(MouseButton::Left) {
            if let Some(d) = drag.as_mut() {
                d.last = vec2(mx, my);
                if d.last.distance(d.start) > 12.0 {
                    d.moved = true;
                }
            }
        }

        if is_mouse_button_released(MouseButton::Left) {
            if let Some(d) = drag.take() {
                if let Some(g) = game.as_mut() {
                    if !d.moved {
                        // Toque corto: seleccionar / deseleccionar.
                        selected = if selected == Some(d.idx) {
                            None
                        } else {
                            Some(d.idx)
                        };
                    } else if let Some(piece) = g.tray[d.idx] {
                        // Arrastre: imantado al hueco válido más cercano.
                        let tr = (d.last.y - layout.board_y) / layout.cell;
                        let tc = (d.last.x - layout.board_x) / layout.cell;
                        if let Some((r, c)) = g.best_placement(&piece, tr, tc, 1.6) {
                            if g.place(d.idx, r, c).is_some() {
                                best = g.best;
                                game::save_best(best);
                            }
                        }
                        selected = None;
                    }
                }
            } else if let Some(tap) = board_tap.take() {
                // Tocar pieza + tocar tablero.
                if let Some(g) = game.as_mut() {
                    if let Some(idx) = selected {
                        if let Some(piece) = g.tray[idx] {
                            let tr = (tap.y - layout.board_y) / layout.cell;
                            let tc = (tap.x - layout.board_x) / layout.cell;
                            if let Some((r, c)) = g.best_placement(&piece, tr, tc, 3.0) {
                                if g.place(idx, r, c).is_some() {
                                    best = g.best;
                                    game::save_best(best);
                                    selected = None;
                                }
                            }
                        }
                    }
                }
            } else {
                board_tap = None;
            }
        }

        // Temporizador de contrarreloj y mensaje de combo.
        if let Some(g) = game.as_mut() {
            if !screen_menu && !g.over {
                if g.mode == Mode::Timed {
                    g.time_left -= get_frame_time();
                    if g.time_left <= 0.0 {
                        g.time_left = 0.0;
                        g.over = true;
                    }
                }
                if g.combo_msg_timer > 0.0 {
                    g.combo_msg_timer -= get_frame_time();
                }
            }
        }

        // ---------- Dibujo ----------
        clear_background(BG);

        if screen_menu {
            draw_text_centered("HACK BLAST", 90.0, 52, LIME);
            draw_text_centered("Puzzle estilo Block Blast", 125.0, 22, MUTED);
            draw_text_centered(
                &format!("RECORD: {}", best),
                160.0,
                24,
                Color::new(1.0, 0.85, 0.10, 1.0),
            );
            let bw = screen_width().min(420.0) * 0.86;
            let bx = (screen_width() - bw) / 2.0;
            let labels = [
                ("CLASICO", Mode::Classic),
                ("RETO DIARIO", Mode::Daily),
                ("CONTRARRELOJ 2 MIN", Mode::Timed),
            ];
            for (i, (label, mode)) in labels.iter().enumerate() {
                let r = Rect::new(bx, 210.0 + i as f32 * 78.0, bw, 60.0);
                menu_btns[i] = (r, *mode);
                draw_button(r, label, LIME, 26);
            }
            draw_text_centered(
                "Arrastra las piezas al tablero.",
                480.0,
                20,
                MUTED,
            );
            draw_text_centered(
                "Completa filas o columnas para limpiarlas.",
                508.0,
                20,
                MUTED,
            );
            draw_text_centered(
                "O toca una pieza y luego toca el tablero.",
                536.0,
                20,
                MUTED,
            );
            draw_text_centered(
                "Si ninguna pieza cabe, fin de partida.",
                564.0,
                20,
                MUTED,
            );
        } else if let Some(g) = game.as_mut() {
            draw_text_centered("HACK BLAST", 52.0, 36, LIME);
            let mins = (g.time_left as i32).max(0) / 60;
            let secs = (g.time_left as i32).max(0) % 60;
            let status = if g.mode == Mode::Timed {
                format!(
                    "PUNTOS: {}   RECORD: {}   {:02}:{:02}",
                    g.score, g.best, mins, secs
                )
            } else {
                format!(
                    "PUNTOS: {}   RECORD: {}   {}",
                    g.score,
                    g.best,
                    g.mode.label()
                )
            };
            draw_text_centered(&status, 88.0, 20, WHITE);
            if g.combo_msg_timer > 0.0 && g.last_combo_mult > 1 {
                draw_text_centered(
                    &format!("COMBO x{}!", g.last_combo_mult),
                    112.0,
                    26,
                    Color::new(1.0, 0.85, 0.10, 1.0),
                );
            }

            // Tablero.
            draw_rectangle(
                layout.board_x - 6.0,
                layout.board_y - 6.0,
                layout.board + 12.0,
                layout.board + 12.0,
                BOARD_BG,
            );
            if selected.is_some() {
                draw_rectangle_lines(
                    layout.board_x - 6.0,
                    layout.board_y - 6.0,
                    layout.board + 12.0,
                    layout.board + 12.0,
                    3.0,
                    LIME,
                );
            }
            for r in 0..8 {
                for c in 0..8 {
                    let x = layout.board_x + c as f32 * layout.cell;
                    let y = layout.board_y + r as f32 * layout.cell;
                    let v = g.board[r][c];
                    if v == 0 {
                        draw_rectangle(
                            x + 1.5,
                            y + 1.5,
                            layout.cell - 3.0,
                            layout.cell - 3.0,
                            CELL_EMPTY,
                        );
                    } else {
                        let color = PALETTE[(v - 1) as usize % 6];
                        draw_rectangle(x + 1.5, y + 1.5, layout.cell - 3.0, layout.cell - 3.0, color);
                        draw_rectangle(
                            x + 3.0,
                            y + 3.0,
                            layout.cell - 6.0,
                            (layout.cell - 6.0) * 0.35,
                            Color::new(1.0, 1.0, 1.0, 0.25),
                        );
                    }
                }
            }

            // Vista previa: pieza arrastrada o seleccionada.
            let preview_piece: Option<Piece> = if let Some(d) = drag.as_ref() {
                g.tray[d.idx]
            } else if let Some(idx) = selected {
                g.tray[idx]
            } else {
                None
            };
            if let Some(piece) = preview_piece {
                let (px, py) = if let Some(d) = drag.as_ref() {
                    (d.last.x, d.last.y)
                } else {
                    (mx, my)
                };
                let tr = (py - layout.board_y) / layout.cell;
                let tc = (px - layout.board_x) / layout.cell;
                let radius = if drag.is_some() { 1.6 } else { 3.0 };
                if let Some((r, c)) = g.best_placement(&piece, tr, tc, radius) {
                    for &(dr, dc) in &piece.cells[..piece.len] {
                        let x = layout.board_x + (c + dc) as f32 * layout.cell;
                        let y = layout.board_y + (r + dr) as f32 * layout.cell;
                        draw_rectangle(
                            x + 1.5,
                            y + 1.5,
                            layout.cell - 3.0,
                            layout.cell - 3.0,
                            Color::new(1.0, 1.0, 1.0, 0.35),
                        );
                    }
                }
            }

            // Bandeja de 3 piezas.
            let slot_w = layout.board / 3.0;
            for i in 0..3 {
                let sx = layout.board_x + i as f32 * slot_w;
                let r = Rect::new(sx + 4.0, layout.tray_y, slot_w - 8.0, layout.tray_h);
                tray_rects[i] = r;
                draw_rectangle(r.x, r.y, r.w, r.h, BOARD_BG);
                let is_active = selected == Some(i)
                    || drag.as_ref().map(|d| d.idx) == Some(i);
                if is_active {
                    draw_rectangle_lines(r.x, r.y, r.w, r.h, 3.0, LIME);
                }
                if let Some(piece) = g.tray[i] {
                    if drag.as_ref().map(|d| d.idx) == Some(i) {
                        continue; // la pieza va flotando con el dedo
                    }
                    let pw = piece.width() as f32;
                    let ph = piece.height() as f32;
                    let cs = ((r.w - 16.0) / pw).min((r.h - 16.0) / ph);
                    let ox = r.x + (r.w - pw * cs) / 2.0;
                    let oy = r.y + (r.h - ph * cs) / 2.0;
                    draw_piece_cells(&piece, ox, oy, cs, if selected == Some(i) { 0.55 } else { 1.0 });
                }
            }

            // Pieza arrastrada flotando sobre el dedo (que no la tape).
            if let Some(d) = drag.as_ref() {
                if d.moved {
                    if let Some(piece) = g.tray[d.idx] {
                        let pw = piece.width() as f32 * layout.cell;
                        let ph = piece.height() as f32 * layout.cell;
                        draw_piece_cells(
                            &piece,
                            d.last.x - pw / 2.0,
                            d.last.y - ph / 2.0 - 80.0,
                            layout.cell,
                            0.95,
                        );
                    }
                }
            }

            // Pantalla de fin de partida.
            if g.over {
                draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.0, 0.0, 0.0, 0.75));
                let pw = screen_width().min(420.0) * 0.86;
                let px = (screen_width() - pw) / 2.0;
                let py = screen_height() / 2.0 - 150.0;
                draw_rectangle(px, py, pw, 300.0, BOARD_BG);
                draw_rectangle_lines(px, py, pw, 300.0, 3.0, LIME);
                draw_text_centered("FIN DE PARTIDA", py + 52.0, 32, LIME);
                draw_text_centered(
                    &format!("Puntos: {}", g.score),
                    py + 96.0,
                    26,
                    WHITE,
                );
                if g.new_best && g.score > 0 {
                    draw_text_centered("¡Nuevo record!", py + 132.0, 26, Color::new(1.0, 0.85, 0.10, 1.0));
                } else {
                    draw_text_centered(
                        &format!("Tu record sigue en {} puntos", g.best),
                        py + 132.0,
                        20,
                        MUTED,
                    );
                }
                let bw2 = pw - 40.0;
                again_rect = Rect::new(px + 20.0, py + 168.0, bw2, 52.0);
                menu_rect = Rect::new(px + 20.0, py + 232.0, bw2, 52.0);
                draw_button(again_rect, "Jugar otra vez", LIME, 24);
                draw_button(menu_rect, "Menu", PURPLE, 24);
            }
        }

        next_frame().await;
    }
}
