#ifndef MINIUCI_BOARD_HPP
#define MINIUCI_BOARD_HPP

#include <array>
#include <cstdint>
#include <optional>
#include <string_view>

#include <raylib.h>

#include "math.hpp"

namespace miniuci {
    enum class PieceColor {Black, White};
    enum class PieceKind {Bishop, King, Knight, Pawn, Queen, Rook};

    struct Piece {
        PieceColor color;
        PieceKind kind;

        auto render(UVec2 position) const noexcept -> void;
    };

    struct PieceAssets {
        Texture2D black_bishop;
        Texture2D black_king;
        Texture2D black_knight;
        Texture2D black_pawn;
        Texture2D black_queen;
        Texture2D black_rook;
        Texture2D white_bishop;
        Texture2D white_king;
        Texture2D white_knight;
        Texture2D white_pawn;
        Texture2D white_queen;
        Texture2D white_rook;
    };

    auto load_piece_assets() noexcept -> void;

    class Board {
    public:
        static constexpr std::uint32_t NUM_ROWS = 8;
        static constexpr std::uint32_t NUM_COLUMNS = 8;
        static constexpr std::uint32_t NUM_SQUARES = NUM_ROWS * NUM_COLUMNS;

        static constexpr int CELL_SIZE = 80;

        static auto from_fen(std::string_view fen) -> Board;

        auto render() const noexcept -> void;

        auto set_square(UVec2 position, Piece piece) -> void;

    private:
        std::array<std::optional<Piece>, NUM_SQUARES> m_pieces;
    };
}

#endif
