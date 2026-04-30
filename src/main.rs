use chess_engine::{ChessBuilder, Player};

fn main() {
    let chess = ChessBuilder::new()
        .set_player(Player::White)
        .place("R", "c3")
        .place("P", "f3")
        .place("p", "c6")
        .build();

    println!("{}", chess.print_board_coordinates());

    // chess.make_move("e2e4");
}
