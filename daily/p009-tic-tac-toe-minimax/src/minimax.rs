//! Searching every possible continuation of a game.

use std::collections::HashMap;

use crate::board::{Board, Outcome, Player};

/// How good a position is for the player about to move, if both sides play
/// perfectly: above zero is a win, below zero a loss, and zero a draw.
///
/// The size counts the squares left empty at the end, plus one. A quick win
/// therefore beats a slow one, and a slow loss beats a quick one. Without this,
/// the player would see that it is winning but might never get round to it.
pub type Score = i32;

/// The value of a finished game to `player`.
fn final_score(board: &Board, outcome: Outcome, player: Player) -> Score {
    let size = board.empty_squares().count() as Score + 1;
    match outcome {
        Outcome::Draw => 0,
        Outcome::Win(winner) if winner == player => size,
        Outcome::Win(_) => -size,
    }
}

/// Plain minimax, with no shortcuts. My best move is the one that leaves my
/// opponent worst off, and my opponent chooses in the same way. What is good
/// for one side is equally bad for the other, so a single function can serve
/// both by flipping the sign each turn.
///
/// `visited` counts every position looked at.
pub fn plain_search(board: &Board, visited: &mut u64) -> Score {
    *visited += 1;
    if let Some(outcome) = board.outcome() {
        return final_score(board, outcome, board.turn());
    }
    board
        .empty_squares()
        .map(|square| -plain_search(&board.play(square), visited))
        .max()
        .expect("an unfinished game has an empty square")
}

/// Minimax that remembers. The same position can be reached by playing the same
/// moves in a different order, and its score does not depend on how the game
/// got there, so each one only needs to be worked out once.
#[derive(Default)]
pub struct Solver {
    known: HashMap<Board, Score>,
}

impl Solver {
    pub fn score(&mut self, board: &Board) -> Score {
        if let Some(score) = self.known.get(board) {
            return *score;
        }
        let score = match board.outcome() {
            Some(outcome) => final_score(board, outcome, board.turn()),
            None => self.rate_moves(board)[0].1,
        };
        self.known.insert(*board, score);
        score
    }

    /// Every legal move with its score for the player making it, best first.
    /// Equal moves stay in the order of their squares.
    pub fn rate_moves(&mut self, board: &Board) -> Vec<(usize, Score)> {
        let mut moves: Vec<(usize, Score)> = board
            .empty_squares()
            .map(|square| (square, -self.score(&board.play(square))))
            .collect();
        moves.sort_by_key(|(_, score)| std::cmp::Reverse(*score));
        moves
    }

    pub fn best_move(&mut self, board: &Board) -> usize {
        self.rate_moves(board)[0].0
    }

    pub fn positions_known(&self) -> usize {
        self.known.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn perfect_play_is_a_draw() {
        assert_eq!(Solver::default().score(&Board::default()), 0);
    }

    #[test]
    fn visits_the_known_number_of_positions() {
        // Both totals are well-known facts about tic-tac-toe.
        let mut visited = 0;
        plain_search(&Board::default(), &mut visited);
        assert_eq!(visited, 549_946);
        let mut solver = Solver::default();
        solver.score(&Board::default());
        assert_eq!(solver.positions_known(), 5_478);
    }

    #[test]
    fn remembering_does_not_change_any_score() {
        let mut solver = Solver::default();
        solver.score(&Board::default());
        // Positions near the start repeat most of the search, so check those
        // with at least three marks.
        let known: Vec<(Board, Score)> = solver.known.into_iter().collect();
        for (board, score) in known {
            if board.empty_squares().count() <= 6 {
                assert_eq!(plain_search(&board, &mut 0), score, "\n{board}");
            }
        }
    }

    #[test]
    fn wins_at_once_when_it_can() {
        // X could also block O at square 5, but finishing the top row is better.
        let board = Board::parse("XX. OO. ...");
        let mut solver = Solver::default();
        assert_eq!(solver.best_move(&board), 2);
        // Four squares are left empty after the winning move.
        assert_eq!(solver.score(&board), 5);
    }

    #[test]
    fn blocks_a_threat() {
        let board = Board::parse("XX. .O. ...");
        assert_eq!(Solver::default().best_move(&board), 2);
    }

    #[test]
    fn puts_off_a_loss_for_as_long_as_possible() {
        // X threatens to finish the diagonal. Blocking it at square 8 only
        // delays X, who can then make two threats at once, but every other
        // move loses straight away.
        let board = Board::parse("XO. .X. ...");
        let moves = Solver::default().rate_moves(&board);
        // Two squares are left empty at the end, instead of four.
        assert_eq!(moves[0], (8, -3));
        assert!(moves[1..].iter().all(|(_, score)| *score == -5));
    }

    #[test]
    fn answers_a_corner_with_the_centre() {
        let board = Board::default().play(0);
        let moves = Solver::default().rate_moves(&board);
        assert_eq!(moves[0], (4, 0));
        assert!(moves[1..].iter().all(|(_, score)| *score < 0));
    }
}
