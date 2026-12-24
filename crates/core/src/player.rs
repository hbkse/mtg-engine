//! Players (rule 102) and the zones each player owns.
//!
//! Rules embodied here: 102.1: a player; 103.4 / 119.1: the starting life total
//! of 20; 119.6 / 104.3b: 0 or less life loses as a state-based action;
//! 104.3c / 121.4: drawing from an empty library loses the next time a player
//! would receive priority (`drew_from_empty_library`); 402.2: the maximum hand
//! size of seven; 401.1 / 401.4: the library, ordered, top first; 404.1 /
//! 404.3: the graveyard, ordered; 400.5 / 401.2: those orders change only
//! when an effect or rule says so (a shuffle, "put on the bottom", ...); 305.2: lands played this turn; 106.4: the
//! mana pool; 104.3a: a player who has left the game (`PlayerStatus`).

use crate::ids::{ObjectId, PlayerId};
use crate::mana::ManaPool;
use serde::{Deserialize, Serialize};

#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub enum PlayerStatus {
    InGame,
    Lost,
    Won,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Player {
    pub id: PlayerId,
    pub name: String,
    pub life: i32,
    /// Rules 122.1 / 122.1f / 107.14: the counters this player has (poison,
    /// energy, ...), keyed in JSON by `CounterKind::key` ("poison",
    /// "energy"); a kind they have none of isn't listed. A state saved
    /// when poison was the only kind kept (`"poison": n`) loads with that
    /// many poison counters (`GameState::players`, `load_players`).
    #[serde(default, with = "crate::object::counter_map")]
    #[schemars(with = "std::collections::BTreeMap<String, u32>")]
    pub counters: std::collections::BTreeMap<crate::object::CounterKind, u32>,
    pub mana_pool: ManaPool,
    /// Index 0 is the top of the library.
    pub library: Vec<ObjectId>,
    pub hand: Vec<ObjectId>,
    /// Last element is the top of the graveyard.
    pub graveyard: Vec<ObjectId>,
    /// Rule 704.5b: attempted to draw from an empty library since the last
    /// state-based action check.
    pub drew_from_empty_library: bool,
    pub mulligans_taken: u32,
    pub kept_hand: bool,
    pub status: PlayerStatus,
    /// Rules 400.11 / 400.11a: cards the player owns outside the game (a
    /// sideboard). They aren't objects in any zone, so nothing in the game
    /// affects them (400.11c) except what brings them in (400.11b).
    #[serde(default, with = "crate::saved_cards::cards")]
    #[schemars(with = "Vec<crate::saved_cards::SavedCard>")]
    pub sideboard: Vec<crate::card::CardDefinition>,
    /// Rules 103.2b / 702.139a: the companion this player revealed from
    /// their sideboard before the game, while it's still there (once put
    /// into their hand, 116.2g, it's `None`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub companion: Option<crate::card::OracleId>,
    /// Rules 702.29a / 702.29c: the names of the cards this player has
    /// cycled this game, one entry each time ("if you've cycled a card
    /// named X four or more times this game").
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cycled_this_game: Vec<String>,
    /// Rules 614.10 / 614.10a: steps this player skips the next occurrence
    /// of, one entry per effect.
    #[serde(default)]
    pub skip_next: Vec<crate::turn::Step>,
    /// Rules 614.10 / 614.10a: how many of their next turns this player
    /// skips.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub turns_to_skip: u32,
    /// Rules 500.11 / 614.10a: how many of their next combat phases this
    /// player skips (every step of each).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub combat_phases_to_skip: u32,
    /// Rules 500.11 / 611.2a: how many of their next combat phases this turn
    /// this player skips, besides `combat_phases_to_skip`; none once the turn
    /// ends.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub combat_phases_to_skip_this_turn: u32,
    /// Rule 702.192a: the names of the spells this player controlled that
    /// have resolved this game (each once), for "the first time a spell you
    /// control with this spell's name has resolved this game".
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub resolved_spell_names: Vec<String>,
    /// Rules 702.195a-b: the enduring story designation, kept for the rest
    /// of the game.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub enduring_story: bool,
    /// Rules 702.131a-c: the city's blessing, kept for the rest of the
    /// game (`mechanics::ascend`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub citys_blessing: bool,
    /// Rule 500.1: how many turns this player has taken this game, the
    /// current one included (extra turns count, 500.7; skipped ones don't,
    /// 614.10a).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub turns_taken: u32,
    /// How many cards this player had in hand as this turn began.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub hand_as_turn_began: u32,
    /// Rule 601.2i: how many spells this player has cast this game (a
    /// spell becomes cast as its casting finishes; a copy put on the stack
    /// isn't cast, 707.10). Counted from when it was first kept: a state
    /// saved before reads 0.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub spells_cast_this_game: u32,
    /// Rules 702.179a-c: this player's speed; `None` until a rule or effect
    /// sets it (702.179b): start your engines! sets it to 1 (704.5aa), the
    /// inherent ability raises it while it's less than 4 (702.179d), and
    /// effects change it (`Effect::ChangeSpeed`; `mechanics::speed`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed: Option<u32>,
    /// Rule 701.54c: how many times the Ring has tempted this player this
    /// game (`mechanics::ring`).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub ring_tempted: u32,
    /// Rule 309.7: the dungeons this player has completed this game, one
    /// entry each time.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub completed_dungeons: Vec<crate::card::OracleId>,
    /// Rule 103.2a: how many cards were in this player's starting
    /// deck: the deck the game began with, without the sideboard (100.4). 0
    /// in a position composed without saying it (`Scenario::starting_deck`)
    /// and in a state saved before it was kept.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub starting_deck_size: u32,
}

impl Player {
    pub fn new(id: PlayerId, name: &str, life: i32) -> Self {
        Player {
            id,
            name: name.to_string(),
            life,
            counters: Default::default(),
            mana_pool: ManaPool::default(),
            library: vec![],
            hand: vec![],
            graveyard: vec![],
            drew_from_empty_library: false,
            mulligans_taken: 0,
            kept_hand: false,
            status: PlayerStatus::InGame,
            sideboard: vec![],
            companion: None,
            cycled_this_game: vec![],
            skip_next: vec![],
            resolved_spell_names: vec![],
            turns_to_skip: 0,
            combat_phases_to_skip: 0,
            combat_phases_to_skip_this_turn: 0,
            enduring_story: false,
            citys_blessing: false,
            turns_taken: 0,
            hand_as_turn_began: 0,
            spells_cast_this_game: 0,
            speed: None,
            ring_tempted: 0,
            completed_dungeons: vec![],
            starting_deck_size: 0,
        }
    }

    /// Rule 122.1: how many counters of `kind` this player has.
    pub fn counter(&self, kind: &crate::object::CounterKind) -> u32 {
        self.counters.get(kind).copied().unwrap_or(0)
    }

    /// Sets how many counters of `kind` this player has (0 removes the
    /// kind). A rule or effect changing them goes through the engine
    /// (`GameState::give_player_counters`); this is for setting up
    /// positions.
    pub fn set_counter(&mut self, kind: crate::object::CounterKind, n: u32) {
        if n == 0 {
            self.counters.remove(&kind);
        } else {
            self.counters.insert(kind, n);
        }
    }

    /// Rule 122.1f: this player's poison counters.
    pub fn poison(&self) -> u32 {
        self.counter(&crate::object::CounterKind::poison())
    }

    /// Sets this player's poison counters (for setting up positions).
    pub fn set_poison(&mut self, n: u32) {
        self.set_counter(crate::object::CounterKind::poison(), n);
    }

    /// Rule 107.14: this player's energy counters ({E}).
    pub fn energy(&self) -> u32 {
        self.counter(&crate::object::CounterKind::energy())
    }

    /// Sets this player's energy counters (for setting up positions).
    pub fn set_energy(&mut self, n: u32) {
        self.set_counter(crate::object::CounterKind::energy(), n);
    }

    pub fn in_game(&self) -> bool {
        self.status == PlayerStatus::InGame
    }
}

/// `GameState::players` as saved: each player as written, or, for a state
/// saved when poison counters were the only kind a player kept, with its
/// `"poison": n` read as `n` poison counters (rule 122.1f).
pub(crate) fn load_players<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Vec<Player>, D::Error> {
    use serde::de::Error as _;
    let saved = Vec::<serde_json::Value>::deserialize(d)?;
    saved
        .into_iter()
        .map(|mut p| {
            if let Some(map) = p.as_object_mut()
                && let Some(poison) = map.remove("poison")
            {
                let n = poison.as_u64().unwrap_or(0);
                let counters = map
                    .entry("counters")
                    .or_insert_with(|| serde_json::json!({}));
                if n > 0
                    && let Some(c) = counters.as_object_mut()
                {
                    c.entry("poison").or_insert(serde_json::json!(n));
                }
            }
            serde_json::from_value(p).map_err(D::Error::custom)
        })
        .collect()
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}
