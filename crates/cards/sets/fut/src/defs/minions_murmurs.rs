use crate::helpers::*;
use crate::ids::MINIONS_MURMURS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Minions' Murmurs: You draw X cards and you lose X life, where X is the number of creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MINIONS_MURMURS, "Minions' Murmurs", "{2}{B}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: count(creatures_you_control()),
            },
            Effect::LoseLife {
                player: PlayerRef::Controller,
                amount: count(creatures_you_control()),
            },
        ]),
    )
}
