use macroquad::prelude::*;

use crate::board::{self, AssetCache};

pub struct State {
    board_state: chess::Board,
    assets: AssetCache,
    selected_square: Option<chess::Square>,
}

impl State {
    pub fn init() -> Self {
        Self {
            board_state: chess::Board::default(),
            assets: AssetCache::init(),
            selected_square: None,
        }
    }

    fn update_selected_square(&mut self) {
        if is_mouse_button_pressed(MouseButton::Left) {
            let mouse_pos: Vec2 = mouse_position().into();
            // TODO: We assume black orientation for now, but this will change.
            let mouse_square = board::position_to_square(mouse_pos, chess::Color::Black);

            match self.selected_square {
                Some(square) if square == mouse_square => self.selected_square = None,
                Some(_) | None => self.selected_square = Some(mouse_square),
            }
        }
    }

    pub fn update(&mut self) {
        self.update_selected_square();
    }

    // TODO: It does not make a lot of sense to have `render` take a mutable reference, since
    // rendering is usually thought of as a read-only operation. However, since our assets are
    // loaded lazily as they are needed, we need to allow this method to mutate state. There are so
    // few assets that maybe it would be best to eagerly load everything when the app starts.
    pub fn render(&mut self) {
        board::draw_background();
        board::draw_pieces(self.board_state, &mut self.assets);

        if let Some(square) = self.selected_square {
            board::fill_square(square, RED.with_alpha(0.4));
        }
    }
}
