use itertools::Itertools;
use macroquad::prelude::*;

use crate::assets;

pub const SQUARE_SIZE: f32 = 100.0;
const SQUARE_COLOR_LIGHT: Color = Color::from_rgba(0xF0, 0xD9, 0xB5, 0xFF);
const SQUARE_COLOR_DARK: Color = Color::from_rgba(0xB5, 0x88, 0x63, 0xFF);

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct BoardPosition {
    row: usize,
    column: usize,
}

fn to_screen_position(square: chess::Square, orientation: chess::Color) -> Vec2 {
    let rank_index = square.get_rank().to_index();
    let file_index = square.get_file().to_index();
    let (row, column) = match orientation {
        chess::Color::White => (7 - rank_index, file_index),
        chess::Color::Black => (rank_index, 7 - file_index),
    };

    Vec2 {
        x: column as f32 * SQUARE_SIZE,
        y: row as f32 * SQUARE_SIZE,
    }
}

/// Convert a screen position to a board position, consisting of a row and column index.
///
/// TODO: The `BoardPosition` structure is not serving a terribly important purpose right now. I
/// might remove it and combine this function with `apply_orientation` to improve symmetry with
/// `to_screen_position`.
fn to_board_position(position: Vec2) -> BoardPosition {
    BoardPosition {
        row: (position.y / SQUARE_SIZE) as usize,
        column: (position.x / SQUARE_SIZE) as usize,
    }
}

/// Convert a board position to a square by applying an orientation.
fn apply_orientation(position: BoardPosition, orientation: chess::Color) -> chess::Square {
    let (rank_index, file_index) = match orientation {
        chess::Color::White => (7 - position.row, position.column),
        chess::Color::Black => (position.row, 7 - position.column),
    };

    let rank = chess::Rank::from_index(rank_index);
    let file = chess::File::from_index(file_index);
    chess::Square::make_square(rank, file)
}

/// Convert a screen position to a board square, accounting for orientation.
pub fn position_to_square(position: Vec2, orientation: chess::Color) -> chess::Square {
    let board_pos = to_board_position(position);
    apply_orientation(board_pos, orientation)
}

fn color_to_string(color: chess::Color) -> &'static str {
    match color {
        chess::Color::White => "white",
        chess::Color::Black => "black",
    }
}

fn piece_to_string(piece: chess::Piece) -> &'static str {
    match piece {
        chess::Piece::Pawn => "pawn",
        chess::Piece::Knight => "knight",
        chess::Piece::Bishop => "bishop",
        chess::Piece::Rook => "rook",
        chess::Piece::Queen => "queen",
        chess::Piece::King => "king",
    }
}

fn get_piece_texture(color: chess::Color, piece: chess::Piece) -> Texture2D {
    let color_str = color_to_string(color);
    let piece_str = piece_to_string(piece);
    let name = format!("{color_str}-{piece_str}");

    assets::get_texture(&name)
}

pub fn fill_square(square: chess::Square, color: Color) {
    // TODO: Assuming black orientation.
    // TODO: We are inconsistent about pos/position. Check this?
    let (x, y) = to_screen_position(square, chess::Color::Black).into();
    draw_rectangle(x, y, SQUARE_SIZE, SQUARE_SIZE, color);
}

fn draw_background() {
    for (x, y) in (0..8).cartesian_product(0..8) {
        let color = if (x + y) % 2 == 0 {
            SQUARE_COLOR_LIGHT
        } else {
            SQUARE_COLOR_DARK
        };

        draw_rectangle(
            x as f32 * SQUARE_SIZE,
            y as f32 * SQUARE_SIZE,
            SQUARE_SIZE,
            SQUARE_SIZE,
            color,
        );
    }
}

fn draw_selected_square(selected: Option<chess::Square>) {
    if let Some(square) = selected {
        fill_square(square, RED.with_alpha(0.4));
    }
}

fn draw_piece_at_position(color: chess::Color, piece: chess::Piece, position: Vec2) {
    let texture = get_piece_texture(color, piece);

    draw_texture_ex(
        &texture,
        position.x,
        position.y,
        WHITE,
        DrawTextureParams {
            dest_size: Some(Vec2::new(SQUARE_SIZE, SQUARE_SIZE)),
            ..Default::default()
        },
    );
}

fn draw_piece_at_square(color: chess::Color, piece: chess::Piece, square: chess::Square) {
    // TODO: Assume black orientation for now.
    let pos = Vec2 {
        x: (7 - square.get_file().to_index()) as f32 * SQUARE_SIZE,
        y: square.get_rank().to_index() as f32 * SQUARE_SIZE,
    };

    draw_piece_at_position(color, piece, pos);
}

fn draw_piece_at_mouse(color: chess::Color, piece: chess::Piece) {
    let mouse_pos: Vec2 = mouse_position().into();

    draw_piece_at_position(color, piece, Vec2 {
        x: mouse_pos.x - SQUARE_SIZE / 2.0,
        y: mouse_pos.y - SQUARE_SIZE / 2.0,
    });
}

fn draw_pieces(board: chess::Board, selected: Option<chess::Square>) {
    let mut held_piece: Option<(chess::Color, chess::Piece)> = None;

    for square in board.combined().clone() {
        // SAFETY: These unwrap calls will never panic since the fact that we got this square right
        // from the bitboard iterator means there must be a piece here.
        let color = board.color_on(square).unwrap();
        let piece = board.piece_on(square).unwrap();
        if selected == Some(square) {
            held_piece = Some((color, piece));
            continue;
        }

        draw_piece_at_square(color, piece, square);
    }

    if let Some((color, piece)) = held_piece {
        draw_piece_at_mouse(color, piece);
    }
}

pub fn draw(board: chess::Board, selected: Option<chess::Square>) {
    draw_background();
    draw_selected_square(selected);
    draw_pieces(board, selected);
}
