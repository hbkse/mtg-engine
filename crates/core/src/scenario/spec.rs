//! A scenario as data: what a client sends to build a position
//! ([`ScenarioSpec`], read from JSON) and how it becomes a [`Scenario`].

use super::Scenario;
use crate::card::{CardDefinition, OracleId};
use crate::ids::PlayerId;
use crate::mana::ManaType;
use crate::object::CounterKind;
use crate::registry;
use crate::state::GameState;
use crate::turn::Step;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A position to build (rule-bypassing setup): every field optional, with
/// `Scenario::new()`'s defaults (two players, player 0 active in their
/// first main phase of turn 1).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ScenarioSpec {
    #[serde(default = "two")]
    pub players: usize,
    #[serde(default)]
    pub active_player: u8,
    #[serde(default)]
    pub step: Option<Step>,
    #[serde(default = "one")]
    pub turn: u32,
    #[serde(default)]
    pub seed: u64,
    /// (player, life).
    #[serde(default)]
    pub life: Vec<(u8, i32)>,
    /// (player, speed): players who have a speed (rule 702.179;
    /// `Scenario::speed`); the others have none.
    #[serde(default)]
    pub speed: Vec<(u8, u32)>,
    /// (player, cards): how many cards that player's starting deck had
    /// (rule 103.2a; `Scenario::starting_deck`); 0 for the others.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub starting_deck: Vec<(u8, u32)>,
    /// Rule 726.1: the monarch (`Scenario::monarch`); absent: no one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub monarch: Option<u8>,
    /// Rule 727.1: the player who has the initiative (`Scenario::initiative`);
    /// absent: no one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub initiative: Option<u8>,
    /// Rule 732.1: day or night as the position begins (`Scenario::day_night`);
    /// absent: neither.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub day_night: Option<crate::mechanics::day_night::DayNight>,
    /// (player, n): how many turns that player has taken this game, the
    /// current one included (rule 500.1; `Scenario::turns_taken`). A player
    /// not listed has taken those `turn` implies: the turns before were
    /// taken in turn order, ending with the active player's current one.
    #[serde(default)]
    pub turns_taken: Vec<(u8, u32)>,
    /// (player, type, amount): mana in that player's pool.
    #[serde(default)]
    pub mana: Vec<(u8, ManaType, u32)>,
    #[serde(default)]
    pub attacked_this_turn: bool,
    #[serde(default)]
    pub zones: Vec<ZoneSpec>,
    /// (player, oracle id, counter kind, amount): counters on the first
    /// card with that oracle id the player owns (`Scenario::counters`); the
    /// kind as `CounterKind::key` ("PlusOnePlusOne", "Loyalty", ...).
    #[serde(default)]
    pub counters: Vec<(u8, String, String, u32)>,
    /// (player, definition): permanents given by their whole definition
    /// rather than a registered card's oracle id, untapped under that
    /// player's control (`Scenario::permanent`): tokens (a token
    /// definition as the registry gives it), which aren't registered cards.
    /// `counters` finds them by their oracle id like any card.
    #[serde(default)]
    pub permanents: Vec<(u8, CardDefinition)>,
    /// (player, oracle id, chosen player): the player chosen as the first
    /// permanent with that oracle id the player controls entered (rules
    /// 614.12a / 607.2d: "as this enters, choose a player";
    /// `Scenario::chosen_player`); absent, its controller's first opponent.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub chosen_players: Vec<(u8, String, u8)>,
}

fn two() -> usize {
    2
}

fn one() -> u32 {
    1
}

/// Cards a player has in one zone of a [`ScenarioSpec`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ZoneSpec {
    pub player: u8,
    /// "battlefield", "battlefield_tapped", "prepared" (on the battlefield
    /// and prepared, rule 723.3a), "hand", "library", "graveyard", "exile",
    /// "exile_on_adventure" (adventurer cards their owner may cast from
    /// exile, rule 716.3d).
    pub zone: String,
    /// Oracle ids, with a card's circled colors if it has them
    /// (`registry::listed_card`); in a library or hand, "unknown" for a card
    /// whose identity isn't known.
    pub cards: Vec<String>,
}

impl ScenarioSpec {
    /// The players this spec puts cards or mana for that `state` doesn't
    /// have: `Err` naming the first, for adding the spec to `state`.
    pub fn check_players(&self, state: &GameState) -> Result<(), String> {
        let n = state.players.len();
        match self
            .zones
            .iter()
            .map(|z| z.player)
            .chain(self.mana.iter().map(|m| m.0))
            .find(|&p| p as usize >= n)
        {
            Some(p) => Err(format!("no player {p} in this game")),
            None => Ok(()),
        }
    }

    /// The scenario this spec describes; `Err` for an unknown card or zone.
    pub fn to_scenario(self) -> Result<Scenario, String> {
        let spec = self;
        let mut sc = Scenario::new()
            .players(spec.players.max(2))
            .active_player(PlayerId(spec.active_player))
            .turn(spec.turn)
            .seed(spec.seed)
            .attacked_this_turn(spec.attacked_this_turn);
        if let Some(step) = spec.step {
            sc = sc.step(step);
        }
        for (p, life) in spec.life {
            sc = sc.life(PlayerId(p), life);
        }
        for (p, speed) in spec.speed {
            sc = sc.speed(PlayerId(p), speed);
        }
        for (p, cards) in spec.starting_deck {
            sc = sc.starting_deck(PlayerId(p), cards);
        }
        if let Some(p) = spec.monarch {
            sc = sc.monarch(PlayerId(p));
        }
        if let Some(p) = spec.initiative {
            sc = sc.initiative(PlayerId(p));
        }
        if let Some(dn) = spec.day_night {
            sc = sc.day_night(dn);
        }
        for (p, n) in spec.turns_taken {
            sc = sc.turns_taken(PlayerId(p), n);
        }
        for (p, kind, n) in spec.mana {
            sc = sc.mana(PlayerId(p), kind, n);
        }
        for (p, def) in spec.permanents {
            sc = sc.permanent(PlayerId(p), def);
        }
        for (p, card, kind, n) in spec.counters {
            sc = sc.counters(
                PlayerId(p),
                &OracleId::new(card),
                CounterKind::from_key(&kind),
                n,
            );
        }
        for (p, card, chosen) in spec.chosen_players {
            sc = sc.chosen_player(PlayerId(p), &OracleId::new(card), PlayerId(chosen));
        }
        for z in spec.zones {
            // "unknown" entries are cards whose identity isn't known (library
            // and hand only); they go after the zone's known cards.
            let unknown = z.cards.iter().filter(|c| c.as_str() == "unknown").count();
            let ids: Vec<OracleId> = z
                .cards
                .iter()
                .filter(|c| c.as_str() != "unknown")
                .map(|c| OracleId::new(c.clone()))
                .collect();
            for id in &ids {
                let Some(card) = registry::listed_card(id) else {
                    return Err(format!("unknown card {id}"));
                };
                // Rule 713.1b: a meld pair's combined back face exists only
                // as a melded permanent.
                if card.is_meld_back_face()
                    && crate::mechanics::meld::melded_permanent(&card).is_none()
                {
                    return Err(format!(
                        "{} is melded from a card that isn't implemented",
                        card.name
                    ));
                }
                if card.is_meld_back_face() && !z.zone.starts_with("battlefield") {
                    return Err(format!(
                        "{} is the combined back face of a meld pair: it can only be on the battlefield",
                        card.name
                    ));
                }
            }
            let p = PlayerId(z.player);
            sc = match z.zone.as_str() {
                "battlefield" => sc.battlefield(p, &ids),
                "battlefield_tapped" => sc.battlefield_tapped(p, &ids),
                "prepared" => ids
                    .iter()
                    .fold(sc.battlefield(p, &ids), |sc, id| sc.prepared(p, id)),
                "hand" => sc.hand(p, &ids),
                "library" => sc.library(p, &ids),
                "graveyard" => sc.graveyard(p, &ids),
                "exile" => sc.exile(p, &ids),
                "exile_on_adventure" => {
                    if let Some(id) = ids
                        .iter()
                        .find(|id| registry::card(id).is_some_and(|c| !c.has_adventure()))
                    {
                        return Err(format!("{id} has no Adventure"));
                    }
                    sc.on_adventure(p, &ids)
                }
                other => return Err(format!("unknown zone {other}")),
            };
            if unknown > 0 {
                sc = match z.zone.as_str() {
                    "library" => sc.unknown_library(p, unknown),
                    "hand" => sc.unknown_hand(p, unknown),
                    other => {
                        return Err(format!(
                            "unknown cards can only be in a library or hand, not {other}"
                        ));
                    }
                };
            }
        }
        Ok(sc)
    }
}
