use crate::helpers::*;
use crate::ids::ELEMENTAL_SPECTACLE;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Elemental Spectacle: Vivid — Create a number of 5/5 red and green Elemental creature tokens equal to the number of colors among permanents you control. Then you gain life equal to the number of creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ELEMENTAL_SPECTACLE, "Elemental Spectacle", "{5}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("ecc", token_ids::ELEMENTAL_5_5_RED_GREEN),
                vivid(),
            ),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: count(creatures_you_control()),
            },
        ]),
    )
}
