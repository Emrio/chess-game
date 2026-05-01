use super::position::{Move, MoveParseFailure};
use super::{Chess, ChessBuilder, Player};

#[test]
fn print_base_game() {
    let game = Chess::new();
    assert_eq!(
        game.print_board(),
        "rnbqkbnr
pppppppp
........
........
........
........
PPPPPPPP
RNBQKBNR"
    )
}

// #[test]
// fn parse_move_ok() {
//     let move1 = "e4h8".parse();

//     assert_eq!(
//         move1,
//         Ok(Move {
//             from: Position::from(Rank(4), File(4)),
//             to: Position {
//                 rank: Rank(7),
//                 file: File(0)
//             },
//             pawn_upgrade: ()
//         })
//     )
// }

#[test]
fn parse_move_wrong_file() {
    let move1 = "e9h8".parse::<Move>();
    let move2 = "e2h0".parse::<Move>();

    assert_eq!(move1, Err(MoveParseFailure::FileOutOfRange));
    assert_eq!(move2, Err(MoveParseFailure::FileOutOfRange));
}

#[test]
fn parse_move_missing_file() {
    let move1 = "eh8x".parse::<Move>();
    let move2 = "e?0h8".parse::<Move>();

    assert_eq!(move1, Err(MoveParseFailure::FileNotADigit));
    assert_eq!(move2, Err(MoveParseFailure::FileNotADigit));
}

#[test]
fn parse_move_wrong_rank() {
    let move1 = "z9h8".parse::<Move>();
    let move2 = "e2_0".parse::<Move>();

    assert_eq!(move1, Err(MoveParseFailure::RankOutOfRange));
    assert_eq!(move2, Err(MoveParseFailure::RankOutOfRange));
}

#[test]
fn parse_move_short() {
    let move1 = "e5".parse::<Move>();
    let move2 = "e5a".parse::<Move>();

    assert_eq!(move1, Err(MoveParseFailure::InputTooShort));
    assert_eq!(move2, Err(MoveParseFailure::InputTooShort));
}

#[test]
fn new_game_pawn_move_e2() {
    let game = Chess::new();

    let moves = game.get_moves("e2".parse().unwrap());

    assert_eq!(moves.len(), 2);
    assert!(moves.contains(&"e3".parse().unwrap()));
    assert!(moves.contains(&"e4".parse().unwrap()));
}

#[test]
fn new_game_pawn_move_a7() {
    let game = ChessBuilder::new()
        .default_disposition()
        .set_player(Player::Black)
        .build();

    let moves = game.get_moves("a7".parse().unwrap());

    assert_eq!(moves.len(), 2);
    assert!(moves.contains(&"a6".parse().unwrap()));
    assert!(moves.contains(&"a5".parse().unwrap()));
}

#[test]
fn moves_pawn_out_of_base_file() {
    let game = ChessBuilder::new()
        .set_player(Player::White)
        .place("P", "a3")
        .build();

    let moves = game.get_moves("a3".parse().unwrap());

    assert_eq!(moves.len(), 1);
    assert!(moves.contains(&"a4".parse().unwrap()));
}

#[test]
fn moves_only_for_next_player() {
    let game = ChessBuilder::new()
        .set_player(Player::Black)
        .place("P", "a3")
        .build();

    let moves = game.get_moves("a3".parse().unwrap());

    assert_eq!(moves, []);
}

#[test]
fn moves_rook() {
    /*
            8 ........
            7 ........
            6 ..p.....
            5 ........
            4 ........
            3 ..R..P..
            2 ........
            1 ........

              abcdefgh
    */

    let game = ChessBuilder::new()
        .set_player(Player::White)
        .place("R", "c3")
        .place("P", "f3")
        .place("p", "c6")
        .build();

    let moves = game.get_moves("c3".parse().unwrap());

    for next_move in &moves {
        println!("{:#}", next_move);
    }

    assert_eq!(moves.len(), 9);
    assert!(moves.contains(&"a3".parse().unwrap()));
    assert!(moves.contains(&"b3".parse().unwrap()));
    assert!(moves.contains(&"d3".parse().unwrap()));
    assert!(moves.contains(&"e3".parse().unwrap()));
    assert!(moves.contains(&"c1".parse().unwrap()));
    assert!(moves.contains(&"c2".parse().unwrap()));
    assert!(moves.contains(&"c4".parse().unwrap()));
    assert!(moves.contains(&"c5".parse().unwrap()));
    assert!(moves.contains(&"c6".parse().unwrap()));
}

#[test]
fn make_move_simple() {
    let mut game = ChessBuilder::new()
        .set_player(Player::White)
        .place("P", "f3")
        .build();

    let final_game = ChessBuilder::new().place("P", "f4").build();

    assert_eq!(game.make_move("f3f4"), "OK");

    assert_eq!(game.print_board(), final_game.print_board());
}

#[test]
fn make_move_pawn_promotion_explicit() {
    let mut game = ChessBuilder::new()
        .set_player(Player::White)
        .place("P", "f7")
        .build();

    let final_game = ChessBuilder::new().place("N", "f8").build();

    assert_eq!(game.make_move("f7f8n"), "OK");

    assert_eq!(game.print_board(), final_game.print_board());
}

#[test]
fn make_move_pawn_promotion_implicit() {
    let mut game = ChessBuilder::new()
        .set_player(Player::Black)
        .place("p", "f2")
        .build();

    let final_game = ChessBuilder::new().place("q", "f1").build();

    assert_eq!(game.make_move("f2f1"), "OK");

    assert_eq!(game.print_board(), final_game.print_board());
}

#[test]
fn make_move_pawn_takes() {
    let mut game = ChessBuilder::new()
        .set_player(Player::Black)
        .place("p", "f5")
        .place("Q", "e4")
        .place("Q", "g4")
        .build();

    let final_game = ChessBuilder::new()
        .place("Q", "e4")
        .place("p", "g4")
        .build();

    let moves = game.get_moves("f5".into());
    assert_eq!(moves.len(), 3);
    assert!(moves.contains(&"e4".into()));
    assert!(moves.contains(&"f4".into()));
    assert!(moves.contains(&"g4".into()));

    assert_eq!(game.make_move("f5g4"), "OK");

    assert_eq!(game.print_board(), final_game.print_board());
}
