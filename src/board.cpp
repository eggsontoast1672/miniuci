#include "board.hpp"

#include <stdexcept>

#include <raylib.h>

namespace miniuci {
    static constexpr auto index_to_position(std::size_t index) -> UVec2 {
        return UVec2 {
            .x = static_cast<std::uint32_t>(index % Board::NUM_COLUMNS),
            .y = static_cast<std::uint32_t>(index / Board::NUM_COLUMNS),
        };
    }

    static constexpr auto position_to_index(UVec2 position) -> std::size_t {
        return position.y * Board::NUM_COLUMNS + position.x;
    }

    auto Piece::render(UVec2 position) const noexcept -> void {
        DrawRectangle(
            position.x * Board::CELL_SIZE,
            position.y * Board::CELL_SIZE,
            Board::CELL_SIZE,
            Board::CELL_SIZE,
            RED
        );
    }

    auto Board::render() const noexcept -> void {
        for (std::size_t i = 0; i < NUM_SQUARES; i++) {
            const auto piece = m_pieces[i];
            const auto position = index_to_position(i);

            if (piece) piece->render(position);
        }
    }

    auto Board::set_square(UVec2 position, Piece piece) -> void {
        if (position.x >= Board::NUM_COLUMNS) throw std::out_of_range{"column index out of range"};
        if (position.y >= Board::NUM_ROWS) throw std::out_of_range{"row index out of range"};

        const auto index = position_to_index(position);

        m_pieces[index] = piece;
    }
}
