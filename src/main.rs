use std::io::{Result, Write, stdin, stdout};

use chess_engine::Chess;

fn main() -> Result<()> {
    let mut chess = Chess::new();

    loop {
        println!("{}", chess.print_board_fancy());

        print!("\t\t\tCommand: ");
        stdout().flush()?;

        let mut input = String::new();
        stdin().read_line(&mut input)?;

        if input.trim() == "exit" {
            break;
        }

        let Some((command, argument)) = input.trim().split_once(" ") else {
            println!("Unknown command.");
            continue;
        };

        match command {
            "show" => println!("\t\t\t{}", chess.moves(argument)),
            "move" => println!("\t\t\t{}", chess.make_move(argument)),
            _ => println!("\t\t\tUnknown command."),
        }
    }

    Ok(())
}
