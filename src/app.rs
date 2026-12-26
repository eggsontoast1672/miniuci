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

    /// Retrieve the piece being held currently, if any.
    ///
    /// This function will return [`None`] if no square is selected, or if a square with no piece is
    /// selected. TODO: Disable selecting squares with no piece on them.
    fn get_held_piece(&self) -> Option<(chess::Color, chess::Piece)> {
        let square = self.selected_square?;
        let color = self.board_state.color_on(square)?;
        let piece = self.board_state.piece_on(square)?;

        Some((color, piece))
    }

    fn handle_click(&mut self, position: Vec2) {
        // If we are:
        //
        // 1. Holding a piece
        // 2. Piece color matches color to move

        // TODO: We assume black orientation for now, but this will change.
        let mouse_square = board::position_to_square(position, chess::Color::Black);

        let side_to_move = self.board_state.side_to_move();

        if let Some((color, piece)) = self.get_held_piece() {
            // We are holding onto a piece. We can safely assume that its color matches the side to
            // move.

            // Try to make a move.
            let x = chess::ChessMove::new(self.selected_square.unwrap(), mouse_square, None);
            self.board_state = self.board_state.make_move_new(x);
        } else {
            // We only want to do something if the clicked square contains a piece whose color
            // matches the side to move.
        }

        // Check if there is a black piece on this square. TODO: Check if there is a piece
        // matching the current orientation on this square.
        // match (
        //     self.selected_square,
        //     self.board_state.color_on(mouse_square),
        // ) {
        //     (_, Some(color)) if color == side_to_move => {
        //         if self.selected_square == Some(mouse_square) {
        //             self.selected_square = None;
        //         } else {
        //             self.selected_square = Some(mouse_square);
        //         }
        //     }
        //     _ => self.selected_square = None,
        // }
    }

    pub fn update(&mut self) {
        if is_mouse_button_pressed(MouseButton::Left) {
            let mouse_pos: Vec2 = mouse_position().into();
            self.handle_click(mouse_pos);
        }
    }

    // TODO: It does not make a lot of sense to have `render` take a mutable reference, since
    // rendering is usually thought of as a read-only operation. However, since our assets are
    // loaded lazily as they are needed, we need to allow this method to mutate state. There are so
    // few assets that maybe it would be best to eagerly load everything when the app starts.
    pub fn render(&mut self) {
        board::draw(self.board_state, self.selected_square);
    }
}
