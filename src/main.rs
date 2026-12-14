use std::collections::HashMap;
use std::rc::Rc;

use itertools::Itertools;

use macroquad::prelude::*;

use pollster::FutureExt;

const SQUARE_SIZE: f32 = 100.0;
const SQUARE_COLOR_LIGHT: Color = Color::from_rgba(0xF0, 0xD9, 0xB5, 0xFF);
const SQUARE_COLOR_DARK: Color = Color::from_rgba(0xB5, 0x88, 0x63, 0xFF);

type ColorPiece = (chess::Color, chess::Piece);

struct AssetCache {
    assets_by_name: HashMap<ColorPiece, Rc<Texture2D>>,
}

impl AssetCache {
    fn init() -> Self {
        Self {
            assets_by_name: HashMap::new(),
        }
    }

    fn format_color(color: chess::Color) -> &'static str {
        match color {
            chess::Color::White => "white",
            chess::Color::Black => "black",
        }
    }

    fn format_piece(piece: chess::Piece) -> &'static str {
        match piece {
            chess::Piece::Pawn => "pawn",
            chess::Piece::Knight => "knight",
            chess::Piece::Bishop => "bishop",
            chess::Piece::Rook => "rook",
            chess::Piece::Queen => "queen",
            chess::Piece::King => "king",
        }
    }

    fn get_asset_path(color: chess::Color, piece: chess::Piece) -> String {
        let color_str = Self::format_color(color);
        let piece_str = Self::format_piece(piece);

        format!("assets/{color_str}-{piece_str}.png")
    }

    fn load(&mut self, color: chess::Color, piece: chess::Piece) -> Rc<Texture2D> {
        if let Some(texture) = self.assets_by_name.get(&(color, piece)) {
            return texture.clone();
        }

        let path = Self::get_asset_path(color, piece);
        let texture = Rc::new(load_texture(&path).block_on().unwrap());
        self.assets_by_name.insert((color, piece), texture.clone());
        texture
    }
}

fn draw_board_background() {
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

fn draw_board_pieces(board: chess::Board, assets: &mut AssetCache) {
    for square in board.combined().clone() {
        // SAFETY: These unwrap calls will never panic since the fact that we got this square right
        // from the bitboard iterator means there must be a piece here.
        let color = board.color_on(square).unwrap();
        let piece = board.piece_on(square).unwrap();
        let texture = assets.load(color, piece);

        // TODO: Assume black orientation for now.
        draw_texture_ex(
            &texture,
            (7 - square.get_file().to_index()) as f32 * SQUARE_SIZE,
            square.get_rank().to_index() as f32 * SQUARE_SIZE,
            WHITE,
            DrawTextureParams {
                dest_size: Some(Vec2::new(SQUARE_SIZE, SQUARE_SIZE)),
                ..Default::default()
            },
        );
    }
}

fn window_conf() -> Conf {
    Conf {
        window_title: "MiniUCI".to_owned(),
        window_width: SQUARE_SIZE as i32 * 8,
        window_height: SQUARE_SIZE as i32 * 8,
        window_resizable: false,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut assets = AssetCache::init();
    let board = chess::Board::default();

    loop {
        clear_background(BLACK);
        draw_board_background();
        draw_board_pieces(board, &mut assets);
        next_frame().await;
    }
}
