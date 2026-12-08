#ifndef MINIUCI_BOARD_HPP
#define MINIUCI_BOARD_HPP

#include <array>
#include <cstdint>
#include <optional>

#include "math.hpp"

namespace miniuci {
    enum class PieceColor {Black, White};
    enum class PieceKind {Bishop, King, Knight, Pawn, Queen, Rook};

    struct Piece {
        PieceColor color;
        PieceKind kind;

        auto render(UVec2 position) const noexcept -> void;
    };

    class Board {
    public:
        static constexpr std::uint32_t NUM_ROWS = 8;
        static constexpr std::uint32_t NUM_COLUMNS = 8;
        static constexpr std::uint32_t NUM_SQUARES = NUM_ROWS * NUM_COLUMNS;

        static constexpr int CELL_SIZE = 80;

        auto render() const noexcept -> void;

        auto set_square(UVec2 position, Piece piece) -> void;

    private:
        std::array<std::optional<Piece>, NUM_SQUARES> m_pieces;
    };
}

#endif
