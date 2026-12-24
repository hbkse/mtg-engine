use crate::helpers::*;
use crate::ids::FATEFUL_HANDOFF;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::TargetSpec;

// Fateful Handoff: Draw cards equal to the mana value of target artifact or creature you control. An opponent gains control of that permanent.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FATEFUL_HANDOFF, "Fateful Handoff", "{3}{B}").spell(
        vec![TargetSpec::object(artifact_or_creature().you_control())],
        Effect::seq(vec![
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::ManaValue,
                },
            },
            // Two-player exactness: the opponent.
            Effect::GainControl {
                what: Objects::Target(0),
                player: PlayerRef::EachOpponent,
                until_end_of_turn: false,
            },
        ]),
    )
}
