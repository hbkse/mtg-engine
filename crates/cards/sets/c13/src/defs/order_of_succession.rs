use crate::helpers::*;
use crate::ids::ORDER_OF_SUCCESSION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Order of Succession: Choose left or right. Starting with you and proceeding in the chosen direction, each player chooses a creature controlled by the next player in that direction. Each player gains control of the creature they chose.
pub fn card() -> CardDefinition {
    let chooses = |player: PlayerRef, theirs: ObjectFilter, name: &'static str| {
        Effect::choose_objects(player, theirs, 1).named(name)
    };
    let gains = |player: PlayerRef, name: &'static str| Effect::GainControl {
        what: Objects::named(name),
        player,
        until_end_of_turn: false,
    };
    CardDefinition::sorcery(ORDER_OF_SUCCESSION, "Order of Succession", "{3}{U}").spell(
        vec![],
        Effect::seq(vec![
            // Two players: the next player in either direction is the other.
            Effect::ChooseDirection,
            chooses(
                PlayerRef::Controller,
                ObjectFilter::creature().opponent_controls(),
                "yours",
            ),
            chooses(PlayerRef::EachOpponent, creatures_you_control(), "theirs"),
            gains(PlayerRef::Controller, "yours"),
            gains(PlayerRef::EachOpponent, "theirs"),
        ]),
    )
}
