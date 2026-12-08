#include <raylib.h>

#include "board.hpp"

static constexpr int WINDOW_WIDTH = miniuci::Board::CELL_SIZE * 8;
static constexpr int WINDOW_HEIGHT = miniuci::Board::CELL_SIZE * 8;

static auto get_cell_color(int x, int y) -> Color {
    static constexpr Color LIGHT = {0xF0, 0xD9, 0xB5, 0xFF};
    static constexpr Color DARK = {0xB5, 0x88, 0x63, 0xFF};

    if ((x + y) % 2 == 0) {
        return LIGHT;
    } else {
        return DARK;
    }
}

static auto draw_grid() -> void {
    for (int y = 0; y < 8; y++) {
        for (int x = 0; x < 8; x++) {
            const auto color = get_cell_color(x, y);

            DrawRectangle(
                x * miniuci::Board::CELL_SIZE,
                y * miniuci::Board::CELL_SIZE,
                miniuci::Board::CELL_SIZE,
                miniuci::Board::CELL_SIZE,
                color
            );
        }
    }
}

auto main() -> int {
    SetTraceLogLevel(LOG_WARNING);
    InitWindow(WINDOW_WIDTH, WINDOW_HEIGHT, "MiniUCI");
    SetTargetFPS(60);

    miniuci::load_piece_assets();

    miniuci::Board board;

    board.set_square({3, 7}, miniuci::Piece {
        miniuci::PieceColor::White,
        miniuci::PieceKind::Queen
    });

    while (!WindowShouldClose()) {
        BeginDrawing();

        ClearBackground(BLACK);

        draw_grid();
        board.render();

        EndDrawing();
    }

    CloseWindow();
}
