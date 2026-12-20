use macroquad::prelude::*;

use crate::assets;
use crate::board;

pub struct State {
    board_state: chess::Board,
    selected_square: Option<chess::Square>,
}

impl State {
    pub fn init() -> Self {
        assets::load_all_textures();

        Self {
            board_state: chess::Board::default(),
            selected_square: None,
        }
    }

    fn update_selected_square(&mut self) {
        if is_mouse_button_pressed(MouseButton::Left) {
            let mouse_pos: Vec2 = mouse_position().into();
            // TODO: We assume black orientation for now, but this will change.
            let mouse_square = board::position_to_square(mouse_pos, chess::Color::Black);

            // Check if there is a black piece on this square. TODO: Check if there is a piece
            // matching the current orientation on this square.
            match (
                self.selected_square,
                self.board_state.color_on(mouse_square),
            ) {
                (_, Some(chess::Color::White)) => {
                    if self.selected_square == Some(mouse_square) {
                        self.selected_square = None;
                    } else {
                        self.selected_square = Some(mouse_square);
                    }
                }
                _ => self.selected_square = None,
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
        board::draw(self.board_state, self.selected_square);
    }
}
