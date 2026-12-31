//! The rules of tic-tac-toe.

use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Player {
    X,
    O,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Win(Player),
    Draw,
}

/// The squares are numbered 0 to 8, left to right and top to bottom.
const LINES: [[usize; 3]; 8] = [
    [0, 1, 2],
    [3, 4, 5],
    [6, 7, 8],
    [0, 3, 6],
    [1, 4, 7],
    [2, 5, 8],
    [0, 4, 8],
    [2, 4, 6],
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Board {
    squares: [Option<Player>; 9],
}

impl Board {
    /// Reads a board such as `"XO. .X. ..O"`, where a dot is an empty square.
    #[cfg(test)]
    pub fn parse(text: &str) -> Self {
        let mut board = Self::default();
        let marks = text.chars().filter(|c| !c.is_whitespace());
        for (square, mark) in board.squares.iter_mut().zip(marks) {
            *square = match mark {
                'X' => Some(Player::X),
                'O' => Some(Player::O),
                _ => None,
            };
        }
        board
    }

    /// Whose turn it is. X goes first, so X moves whenever the counts match.
    pub fn turn(&self) -> Player {
        if self.empty_squares().count() % 2 == 1 {
            Player::X
        } else {
            Player::O
        }
    }

    pub fn empty_squares(&self) -> impl Iterator<Item = usize> + use<> {
        let squares = self.squares;
        (0..9).filter(move |square| squares[*square].is_none())
    }

    /// The board after the player whose turn it is takes a square.
    pub fn play(&self, square: usize) -> Self {
        assert!(self.squares[square].is_none(), "square {square} is taken");
        let mut next = *self;
        next.squares[square] = Some(self.turn());
        next
    }

    /// How the game ended, or `None` if it is still going.
    pub fn outcome(&self) -> Option<Outcome> {
        for line in LINES {
            let [a, b, c] = line.map(|square| self.squares[square]);
            if a == b && b == c {
                // Three empty squares also match, but nobody has won there.
                if let Some(player) = a {
                    return Some(Outcome::Win(player));
                }
            }
        }
        let full = self.squares.iter().all(Option::is_some);
        full.then_some(Outcome::Draw)
    }
}

impl fmt::Display for Board {
    /// Empty squares show their number, so a person can say where to play.
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for (square, mark) in self.squares.iter().enumerate() {
            let space = if square % 3 == 0 { "  " } else { " " };
            match mark {
                Some(player) => write!(f, "{space}{player:?}")?,
                None => write!(f, "{space}{}", square + 1)?,
            }
            if square % 3 == 2 {
                writeln!(f)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_every_winning_line() {
        for line in LINES {
            let mut board = Board::default();
            for square in line {
                assert_eq!(board.outcome(), None);
                board.squares[square] = Some(Player::O);
            }
            assert_eq!(board.outcome(), Some(Outcome::Win(Player::O)));
        }
    }

    #[test]
    fn a_full_board_without_a_line_is_a_draw() {
        let board = Board::parse("XOX XOO OXX");
        assert_eq!(board.outcome(), Some(Outcome::Draw));
    }

    #[test]
    fn a_win_on_the_last_square_is_not_a_draw() {
        let board = Board::parse("XOX OXO OXX");
        assert_eq!(board.outcome(), Some(Outcome::Win(Player::X)));
    }

    #[test]
    fn players_take_turns() {
        let board = Board::default();
        assert_eq!(board.turn(), Player::X);
        let board = board.play(4);
        assert_eq!(board.turn(), Player::O);
        assert_eq!(board.play(0), Board::parse("O.. .X. ..."));
    }
}
