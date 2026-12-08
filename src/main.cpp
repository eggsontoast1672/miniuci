#include <raylib.h>

static constexpr int CELL_SIZE = 80;
static constexpr int WINDOW_WIDTH = CELL_SIZE * 8;
static constexpr int WINDOW_HEIGHT = CELL_SIZE * 8;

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

            DrawRectangle(x * CELL_SIZE, y * CELL_SIZE, CELL_SIZE, CELL_SIZE, color);
        }
    }
}

auto main() -> int {
    InitWindow(WINDOW_WIDTH, WINDOW_HEIGHT, "MiniUCI");
    SetTargetFPS(60);

    while (!WindowShouldClose()) {
        BeginDrawing();
        ClearBackground(BLACK);
        draw_grid();
        EndDrawing();
    }

    CloseWindow();
}
