use crate::helpers::*;
use crate::ids::CIRITH_UNGOL_PATROL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Cirith Ungol Patrol: {1}, {T}, Sacrifice another creature: Draw a card, then create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CIRITH_UNGOL_PATROL,
        "Cirith Ungol Patrol",
        "{4}{B}",
        &["Orc", "Soldier"],
        4,
        5,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}"),
                Cost::Tap,
                Cost::SacrificeMatching(creatures_you_control().other()),
            ],
            vec![],
            Effect::seq(vec![
                Effect::draw(1),
                Effect::create_tokens(token("ltr", token_ids::FOOD), 1),
            ]),
        )
        .with_text("{1}, {T}, Sacrifice another creature: Draw a card, then create a Food token."),
    )
}
