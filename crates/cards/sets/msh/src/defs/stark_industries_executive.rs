use crate::helpers::*;
use crate::ids::STARK_INDUSTRIES_EXECUTIVE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Stark Industries Executive: {2}, {T}: Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STARK_INDUSTRIES_EXECUTIVE,
        "Stark Industries Executive",
        "{R}",
        &["Human", "Advisor"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![],
            Effect::create_tokens(token("msh", token_ids::TREASURE), 1),
        )
        .with_text("{2}, {T}: Create a Treasure token."),
    )
}
