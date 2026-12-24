use crate::helpers::*;
use crate::ids::THRABEN_STANDARD_BEARER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Thraben Standard Bearer: {1}{W}, {T}, Discard a card: Create a 1/1 white Human Soldier creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THRABEN_STANDARD_BEARER,
        "Thraben Standard Bearer",
        "{W}",
        &["Human", "Soldier"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}"), Cost::Tap, Cost::DiscardCard],
            vec![],
            Effect::create_tokens(token("emn", token_ids::HUMAN_SOLDIER_1_1_WHITE), 1),
        )
        .with_text("{1}{W}, {T}, Discard a card: Create a 1/1 white Human Soldier creature token."),
    )
}
