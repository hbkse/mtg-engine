use crate::helpers::*;
use crate::ids::TREASURE_DREDGER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Treasure Dredger: {1}, {T}, Pay 1 life: Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TREASURE_DREDGER,
        "Treasure Dredger",
        "{1}{B}",
        &["Human", "Rogue"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap, Cost::PayLife(1)],
            vec![],
            Effect::create_tokens(token("otj", token_ids::TREASURE), 1),
        )
        .with_text("{1}, {T}, Pay 1 life: Create a Treasure token."),
    )
}
