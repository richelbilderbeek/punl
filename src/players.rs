//! The players of a game: one or two, each with their own lives and level.
//!
//! The sprites:
//!
//! <img src="https://richelbilderbeek.github.io/punl/sprites/player_1.svg" alt="player_1" width="48">
//! <img src="https://richelbilderbeek.github.io/punl/sprites/player_1_solid.svg" alt="player_1_solid" width="48">
//! <img src="https://richelbilderbeek.github.io/punl/sprites/player_2.svg" alt="player_2" width="48">
//! <img src="https://richelbilderbeek.github.io/punl/sprites/player_2_solid.svg" alt="player_2_solid" width="48">

use bevy::prelude::*;
use std::collections::BTreeSet;

/// The number of lives a player starts with
pub const START_LIVES: usize = 3;

/// The players of a game, of which one plays at a time
#[derive(Resource, Debug, Clone, PartialEq)]
pub struct Players {
    /// The number of players: 1 or 2
    pub count: usize,
    /// The index of the player that plays: 0 for player 1, 1 for player 2
    pub current: usize,
    /// The lives left of each player
    pub lives: [usize; 2],
    /// The level each player is at
    pub levels: [usize; 2],
    /// Is the game over for a player?
    pub game_over: [bool; 2],
    /// Does a player start its next level with thick skin?
    pub thick_skin: [bool; 2],
    /// The flashbangs of each player, in Beginner mode
    pub flashbangs: [usize; 2],
    /// The levels in which each player found a key of a house
    pub keys: [BTreeSet<usize>; 2],
    /// The houses each player has been in: the level and the column of the door
    pub houses: [BTreeSet<(usize, usize)>; 2],
}

impl Default for Players {
    fn default() -> Self {
        Players::new(1)
    }
}

impl Players {
    /// A new game for one or two players, who all start at level 1
    #[must_use]
    pub fn new(count: usize) -> Self {
        Players {
            count,
            current: 0,
            lives: [START_LIVES; 2],
            levels: [1; 2],
            game_over: [false; 2],
            thick_skin: [false; 2],
            flashbangs: [crate::flashbang::START_FLASHBANGS; 2],
            keys: Default::default(),
            houses: Default::default(),
        }
    }

    /// The number of the player that plays: 1 or 2
    #[must_use]
    pub fn number(&self) -> usize {
        self.current + 1
    }

    /// The lives left of the player that plays
    #[must_use]
    pub fn lives(&self) -> usize {
        self.lives[self.current]
    }

    /// The level of the player that plays
    #[must_use]
    pub fn level(&self) -> usize {
        self.levels[self.current]
    }

    /// The player that plays died: a player without lives left is out of the game,
    /// else it loses a life. Returns if the game is over for this player
    pub fn die(&mut self) -> bool {
        // A player that died loses its thick skin
        self.thick_skin[self.current] = false;
        if self.lives() == 0 {
            self.game_over[self.current] = true;
        } else {
            self.lives[self.current] -= 1;
        }
        self.game_over[self.current]
    }

    /// With two players, the other player plays next, unless the game is over for that player
    pub fn next(&mut self) {
        let other = 1 - self.current;
        if self.count == 2 && !self.game_over[other] {
            self.current = other;
        }
    }

    /// Is there a player for whom the game is not over?
    #[must_use]
    pub fn anyone_left(&self) -> bool {
        (0..self.count).any(|player| !self.game_over[player])
    }
}

/// The name of a level: its number. For example, level 5 is '5'
#[must_use]
pub fn level_name(number: usize) -> String {
    number.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tests R13.17.3: which level, by its number, e.g. 'Level 5' for the fifth level
    #[test]
    fn levels_are_named_by_their_number() {
        assert_eq!(level_name(1), "1");
        assert_eq!(level_name(4), "4");
        assert_eq!(level_name(5), "5");
        assert_eq!(level_name(32), "32");
    }

    /// Tests R9.8: A player starts with 3 lives
    #[test]
    fn players_start_with_3_lives_at_level_1() {
        let players = Players::new(2);
        assert_eq!(players.number(), 1);
        assert_eq!(players.lives(), 3);
        assert_eq!(players.level(), 1);
        assert_eq!(Players::default(), Players::new(1));
    }

    /// Helps to test R13.19: When a player without lives left dies, a 'Game Over' screen is shown
    #[test]
    fn a_player_without_lives_left_that_dies_is_out() {
        let mut players = Players::new(1);
        for lives_left in [2, 1, 0] {
            assert!(!players.die());
            assert_eq!(players.lives(), lives_left);
        }
        assert!(players.anyone_left());
        assert!(players.die());
        assert!(!players.anyone_left());
    }

    #[test]
    fn with_two_players_the_other_player_plays_next() {
        let mut players = Players::new(2);
        players.next();
        assert_eq!(players.number(), 2);
        players.next();
        assert_eq!(players.number(), 1);
        // A player that is out does not play anymore
        players.game_over[1] = true;
        players.next();
        assert_eq!(players.number(), 1);
        assert!(players.anyone_left());
        // With one player, that player keeps playing
        let mut players = Players::new(1);
        players.next();
        assert_eq!(players.number(), 1);
    }
}
