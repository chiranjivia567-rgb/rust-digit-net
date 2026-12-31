//! Playing whole games, to see how good a player really is.

use crate::board::{Board, Outcome, Player};
use crate::minimax::Solver;
use crate::rng::Rng;

/// Results from one player's point of view.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Record {
    pub wins: u64,
    pub draws: u64,
    pub losses: u64,
}

impl Record {
    pub fn add(&mut self, outcome: Outcome, player: Player) {
        match outcome {
            Outcome::Draw => self.draws += 1,
            Outcome::Win(winner) if winner == player => self.wins += 1,
            Outcome::Win(_) => self.losses += 1,
        }
    }

    pub fn total(&self) -> u64 {
        self.wins + self.draws + self.losses
    }
}

/// Plays one game, asking `choose` for every move of both sides.
pub fn play_game(mut choose: impl FnMut(&Board) -> usize) -> Outcome {
    let mut board = Board::default();
    loop {
        if let Some(outcome) = board.outcome() {
            return outcome;
        }
        board = board.play(choose(&board));
    }
}

pub fn random_move(board: &Board, rng: &mut Rng) -> usize {
    let empty: Vec<usize> = board.empty_squares().collect();
    empty[rng.below(empty.len())]
}

/// Plays the solver, as `player`, against every sequence of moves that an
/// opponent could possibly make. Winning a sample of games would only suggest
/// that it never loses. This checks all of them, so it is a proof.
pub fn face_every_opponent(solver: &mut Solver, player: Player) -> Record {
    let mut record = Record::default();
    explore(solver, player, &Board::default(), &mut record);
    record
}

fn explore(solver: &mut Solver, player: Player, board: &Board, record: &mut Record) {
    if let Some(outcome) = board.outcome() {
        record.add(outcome, player);
    } else if board.turn() == player {
        let square = solver.best_move(board);
        explore(solver, player, &board.play(square), record);
    } else {
        for square in board.empty_squares() {
            explore(solver, player, &board.play(square), record);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn never_loses_to_anyone() {
        let mut solver = Solver::default();
        for player in [Player::X, Player::O] {
            let record = face_every_opponent(&mut solver, player);
            assert_eq!(record.losses, 0);
            assert!(record.wins > 0 && record.draws > 0);
        }
    }

    #[test]
    fn two_perfect_players_draw() {
        let mut solver = Solver::default();
        assert_eq!(play_game(|b| solver.best_move(b)), Outcome::Draw);
    }

    #[test]
    fn records_are_kept_from_the_right_side() {
        let mut record = Record::default();
        record.add(Outcome::Win(Player::X), Player::O);
        record.add(Outcome::Win(Player::O), Player::O);
        record.add(Outcome::Draw, Player::O);
        let expected = Record {
            wins: 1,
            draws: 1,
            losses: 1,
        };
        assert_eq!(record, expected);
        assert_eq!(record.total(), 3);
    }

    #[test]
    fn random_players_are_beatable() {
        // Makes sure that losses are noticed when they do happen.
        let mut rng = Rng::new(1);
        let mut record = Record::default();
        for _ in 0..1000 {
            record.add(play_game(|b| random_move(b, &mut rng)), Player::O);
        }
        assert!(record.losses > 400);
    }
}
