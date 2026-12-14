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

    // TODO: It does not make a lot of sense to have `render` take a mutable reference, since
    // rendering is usually thought of as a read-only operation. However, since our assets are
    // loaded lazily as they are needed, we need to allow this method to mutate state. There are so
    // few assets that maybe it would be best to eagerly load everything when the app starts.
    pub fn render(&mut self) {
        board::draw_background();
        board::draw_pieces(self.board_state, &mut self.assets);
    }
}
