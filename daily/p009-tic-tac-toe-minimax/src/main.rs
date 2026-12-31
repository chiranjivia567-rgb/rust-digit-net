//! A tic-tac-toe player that cannot be beaten. It looks at every way the game
//! could go, assumes that its opponent will always find the best reply, and
//! picks the move that turns out best.

mod board;
mod games;
mod minimax;
mod rng;

use std::io::{self, BufRead, Write};
use std::time::Instant;

use board::{Board, Outcome, Player};
use games::{Record, face_every_opponent, play_game, random_move};
use minimax::{Score, Solver, plain_search};
use rng::Rng;

fn verdict(score: Score) -> &'static str {
    match score {
        1.. => "win",
        0 => "draw",
        _ => "loss",
    }
}

fn print_record(name: &str, record: &Record) {
    println!(
        "  {name:<26} {:>6} {:>6} {:>6} {:>7}",
        record.total(),
        record.wins,
        record.draws,
        record.losses
    );
}

fn main() {
    if std::env::args().any(|argument| argument == "play") {
        play_a_person();
        return;
    }

    println!("Solving the game from an empty board:");
    let mut visited = 0;
    let start = Instant::now();
    let score = plain_search(&Board::default(), &mut visited);
    println!(
        "  plain search:      {visited:>7} positions, {:>5.1} ms",
        start.elapsed().as_secs_f64() * 1000.0
    );
    let mut solver = Solver::default();
    let start = Instant::now();
    assert_eq!(solver.score(&Board::default()), score);
    println!(
        "  with a memory:     {:>7} positions, {:>5.1} ms",
        solver.positions_known(),
        start.elapsed().as_secs_f64() * 1000.0
    );
    println!("  result with perfect play: {}", verdict(score));

    let board = Board::default().play(0);
    println!("\nX opens in a corner. What each reply leads to for O:\n");
    print!("{board}");
    println!();
    for (square, score) in solver.rate_moves(&board) {
        println!("  {}: {}", square + 1, verdict(score));
    }

    println!("\nA game between two perfect players:\n");
    let mut moves = Vec::new();
    let mut last = Board::default();
    let outcome = play_game(|board| {
        let square = solver.best_move(board);
        moves.push(format!("{:?}{}", board.turn(), square + 1));
        last = board.play(square);
        square
    });
    print!("{last}");
    println!("\n  {}: {outcome:?}", moves.join(" "));

    let mut rng = Rng::new(9);
    println!("\nResults                       games   wins  draws  losses");
    for player in [Player::X, Player::O] {
        let mut guesser = Record::default();
        let mut perfect = Record::default();
        for _ in 0..10_000 {
            guesser.add(play_game(|b| random_move(b, &mut rng)), player);
            let outcome = play_game(|board| {
                if board.turn() == player {
                    solver.best_move(board)
                } else {
                    random_move(board, &mut rng)
                }
            });
            perfect.add(outcome, player);
        }
        print_record(&format!("random {player:?} v random"), &guesser);
        print_record(&format!("minimax {player:?} v random"), &perfect);
        let every = face_every_opponent(&mut solver, player);
        print_record(&format!("minimax {player:?} v every game"), &every);
    }
    println!("\n\"Every game\" tries all the moves an opponent could ever make, so");
    println!("no losses there means that it really cannot be beaten.");
    println!("Add `-- play` to the command to try it yourself.");
}

/// Lets a person play as X from the keyboard.
fn play_a_person() {
    let mut solver = Solver::default();
    let mut lines = io::stdin().lock().lines();
    let mut board = Board::default();
    println!("You are X. Type the number of a square.\n");
    while board.outcome().is_none() {
        if board.turn() == Player::O {
            let square = solver.best_move(&board);
            println!("\n  O plays {}\n", square + 1);
            board = board.play(square);
            continue;
        }
        print!("{board}\nYour move: ");
        io::stdout().flush().expect("the screen can be written to");
        let Some(Ok(line)) = lines.next() else {
            println!("\nGoodbye!");
            return;
        };
        let wanted = line.trim().parse::<usize>().ok();
        match board.empty_squares().find(|s| Some(s + 1) == wanted) {
            Some(square) => board = board.play(square),
            None => println!("\nPlease type the number of an empty square.\n"),
        }
    }
    print!("\n{board}\n");
    match board.outcome() {
        Some(Outcome::Win(Player::X)) => println!("You win!"),
        Some(Outcome::Win(Player::O)) => println!("O wins."),
        _ => println!("A draw."),
    }
}
