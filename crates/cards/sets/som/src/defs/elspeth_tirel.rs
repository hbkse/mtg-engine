use crate::helpers::*;
use crate::ids::ELSPETH_TIREL;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};

// Elspeth Tirel: +2: You gain 1 life for each creature you control.
// −2: Create three 1/1 white Soldier creature tokens.
// −5: Destroy all other permanents except for lands and tokens.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(ELSPETH_TIREL, "Elspeth Tirel", "{3}{W}{W}", "Elspeth", 4)
        .legendary()
        .with_ability(
            Ability::loyalty(
                2,
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: count(creatures_you_control()),
                },
            )
            .with_text("+2: You gain 1 life for each creature you control."),
        )
        .with_ability(
            Ability::loyalty(
                -2,
                vec![],
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("som", token_ids::SOLDIER_1_1_WHITE),
                    Amount::Fixed(3),
                ),
            )
            .with_text("−2: Create three 1/1 white Soldier creature tokens."),
        )
        .with_ability(
            Ability::loyalty(
                -5,
                vec![],
                Effect::Destroy(Objects::Matching(nonland_permanent().other().token(false))),
            )
            .with_text("−5: Destroy all other permanents except for lands and tokens."),
        )
}
