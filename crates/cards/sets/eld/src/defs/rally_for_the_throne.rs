use crate::helpers::*;
use crate::ids::RALLY_FOR_THE_THRONE;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::mana::ManaType;

// Rally for the Throne: Create two 1/1 white Human creature tokens.
// Adamant — If at least three white mana was spent to cast this spell, you gain 1 life for each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RALLY_FOR_THE_THRONE, "Rally for the Throne", "{2}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens(token("eld", token_ids::HUMAN_1_1_WHITE), 2),
            Effect::when(
                adamant(ManaType::White),
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: count(creatures_you_control()),
                },
            ),
        ]),
    )
}
