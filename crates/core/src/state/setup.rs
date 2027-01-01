//! The players, decks and rules a game starts with (rule 103).

use crate::card::CardDefinition;
use crate::ids::PlayerId;
use serde::{Deserialize, Serialize};

/// Rule 103.5: bookkeeping for the current mulligan round.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct MulliganState {
    /// (player, chose to mulligan) for players who decided this round.
    pub decided: Vec<(PlayerId, bool)>,
    /// Rule 103.6: players who have taken their opening-hand actions.
    pub opening_actions_done: Vec<PlayerId>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct PlayerConfig {
    pub name: String,
    /// The deck; index 0 is the top of the library before shuffling.
    pub deck: Vec<CardDefinition>,
    /// Rules 100.4 / 400.11a: the player's sideboard, their cards outside
    /// the game (`Player::sideboard`), which a wish or learn may bring in.
    #[serde(default)]
    pub sideboard: Vec<CardDefinition>,
    /// Rules 103.2b / 702.139a: the card of the sideboard (its index) the
    /// player reveals as their companion; the game refuses to start if it
    /// has no companion ability or the deck doesn't meet its condition.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub companion: Option<usize>,
}

impl PlayerConfig {
    /// A player with this deck and no sideboard.
    pub fn new(name: impl Into<String>, deck: Vec<CardDefinition>) -> Self {
        PlayerConfig {
            name: name.into(),
            deck,
            sideboard: vec![],
            companion: None,
        }
    }

    /// With this sideboard (rule 100.4).
    pub fn with_sideboard(mut self, sideboard: Vec<CardDefinition>) -> Self {
        self.sideboard = sideboard;
        self
    }

    /// Revealing the sideboard card at `index` as their companion (rules
    /// 103.2b, 702.139a).
    pub fn with_companion(mut self, index: usize) -> Self {
        self.companion = Some(index);
        self
    }
}

fn sixty() -> u32 {
    60
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct GameConfig {
    pub players: Vec<PlayerConfig>,
    pub seed: u64,
    /// Set to `false` in tests to keep decks in the given order.
    pub shuffle: bool,
    /// `None` picks at random (rule 103.1).
    pub starting_player: Option<PlayerId>,
    /// Set to `false` to skip the mulligan decisions (everyone keeps).
    pub mulligans: bool,
    pub starting_life: i32,
    /// Rule 100.2a: the format's minimum deck size (60 constructed, 40
    /// limited), for "at least N cards more than the minimum deck size".
    #[serde(default = "sixty")]
    pub minimum_deck_size: u32,
}

impl GameConfig {
    /// Rule 100.1a: a two-player game.
    pub fn two_player(deck_a: Vec<CardDefinition>, deck_b: Vec<CardDefinition>) -> Self {
        GameConfig {
            players: vec![
                PlayerConfig::new("Player 1", deck_a),
                PlayerConfig::new("Player 2", deck_b),
            ],
            seed: 0,
            shuffle: true,
            starting_player: None,
            mulligans: true,
            starting_life: 20,
            minimum_deck_size: 60,
        }
    }

    /// `player`'s sideboard (rule 100.4): their cards outside the game.
    pub fn with_sideboard(mut self, player: PlayerId, sideboard: Vec<CardDefinition>) -> Self {
        if let Some(p) = self.players.get_mut(player.0 as usize) {
            p.sideboard = sideboard;
        }
        self
    }

    /// `player` reveals the card of their sideboard at `index` as their
    /// companion (rules 103.2b, 702.139a).
    pub fn with_companion(mut self, player: PlayerId, index: usize) -> Self {
        if let Some(p) = self.players.get_mut(player.0 as usize) {
            p.companion = Some(index);
        }
        self
    }

    /// The format's minimum deck size (rule 100.2a).
    pub fn with_minimum_deck_size(mut self, n: u32) -> Self {
        self.minimum_deck_size = n;
        self
    }
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum SetupError {
    #[error("a game needs at least two players")]
    NotEnoughPlayers,
    #[error("player {0} has an empty deck")]
    EmptyDeck(usize),
    #[error("starting player {0} does not exist")]
    NoSuchStartingPlayer(PlayerId),
    /// Rule 702.139a: the card revealed as player N's companion isn't in
    /// their sideboard or has no companion ability.
    #[error("player {0}'s companion is not a sideboard card with companion")]
    NotACompanion(usize),
    /// Rules 103.2b / 702.139a: player N's starting deck doesn't meet their
    /// companion's condition.
    #[error("player {0}'s starting deck doesn't meet their companion's condition")]
    CompanionConditionNotMet(usize),
}
