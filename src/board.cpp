#include "board.hpp"

#include <ranges>
#include <stdexcept>

#include <raylib.h>

#define MINIUCI_ASSET(name) ("assets/" name ".png")

namespace miniuci {
    static PieceAssets g_piece_assets;

    static constexpr auto index_to_position(std::size_t index) -> UVec2 {
        return UVec2 {
            .x = static_cast<std::uint32_t>(index % Board::NUM_COLUMNS),
            .y = static_cast<std::uint32_t>(index / Board::NUM_COLUMNS),
        };
    }

    static constexpr auto position_to_index(UVec2 position) -> std::size_t {
        return position.y * Board::NUM_COLUMNS + position.x;
    }

    static auto get_piece_texture(Piece piece) -> Texture2D {
        switch (piece.color) {
        case PieceColor::Black:
            switch (piece.kind) {
            case PieceKind::Bishop: return g_piece_assets.black_bishop;
            case PieceKind::King: return g_piece_assets.black_king;
            case PieceKind::Knight: return g_piece_assets.black_knight;
            case PieceKind::Pawn: return g_piece_assets.black_pawn;
            case PieceKind::Queen: return g_piece_assets.black_queen;
            case PieceKind::Rook: return g_piece_assets.black_rook;
            }
        case PieceColor::White:
            switch (piece.kind) {
            case PieceKind::Bishop: return g_piece_assets.white_bishop;
            case PieceKind::King: return g_piece_assets.white_king;
            case PieceKind::Knight: return g_piece_assets.white_knight;
            case PieceKind::Pawn: return g_piece_assets.white_pawn;
            case PieceKind::Queen: return g_piece_assets.white_queen;
            case PieceKind::Rook: return g_piece_assets.white_rook;
            }
        }

        throw std::runtime_error{"invalid value of type 'Piece'"};
    }

    auto Piece::render(UVec2 position) const noexcept -> void {
        const auto texture = get_piece_texture(*this);
        const Rectangle source = {0, 0, static_cast<float>(texture.width), static_cast<float>(texture.height)};
        const Rectangle dest = {
            static_cast<float>(position.x * Board::CELL_SIZE),
            static_cast<float>(position.y * Board::CELL_SIZE),
            Board::CELL_SIZE,
            Board::CELL_SIZE
        };

        DrawTexturePro(texture, source, dest, {0, 0}, 0, WHITE);
    }

    auto load_piece_assets() noexcept -> void {
        g_piece_assets.black_bishop = LoadTexture(MINIUCI_ASSET("black-bishop"));
        g_piece_assets.black_king = LoadTexture(MINIUCI_ASSET("black-king"));
        g_piece_assets.black_knight = LoadTexture(MINIUCI_ASSET("black-knight"));
        g_piece_assets.black_pawn = LoadTexture(MINIUCI_ASSET("black-pawn"));
        g_piece_assets.black_queen = LoadTexture(MINIUCI_ASSET("black-queen"));
        g_piece_assets.black_rook = LoadTexture(MINIUCI_ASSET("black-rook"));
        g_piece_assets.white_bishop = LoadTexture(MINIUCI_ASSET("white-bishop"));
        g_piece_assets.white_king = LoadTexture(MINIUCI_ASSET("white-king"));
        g_piece_assets.white_knight = LoadTexture(MINIUCI_ASSET("white-knight"));
        g_piece_assets.white_pawn = LoadTexture(MINIUCI_ASSET("white-pawn"));
        g_piece_assets.white_queen = LoadTexture(MINIUCI_ASSET("white-queen"));
        g_piece_assets.white_rook = LoadTexture(MINIUCI_ASSET("white-rook"));
    }

    auto Board::from_fen(std::string_view fen) -> Board {
        static_assert(false, "todo");

        Board board {};
        std::size_t piece_index = 0;

        for (const auto [index, c] : std::ranges::views::enumerate(fen)) {
            if (std::isdigit(c)) {
                piece_index += c - '0';
                continue;
            }
        }

        return board;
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
