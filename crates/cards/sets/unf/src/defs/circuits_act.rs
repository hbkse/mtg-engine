use crate::helpers::*;
use crate::ids::CIRCUITS_ACT;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Circuits Act: Roll three six-sided dice. For each different result, create a 1/1 white Clown Robot artifact creature token.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CIRCUITS_ACT, "Circuits Act", "{2}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::roll_dice(Amount::Fixed(3), 6),
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("unf", token_ids::CLOWN_ROBOT),
                Amount::different_results(),
            ),
        ]),
    )
}
