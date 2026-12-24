use crate::helpers::*;
use crate::ids::THIRD_PATH_ICONOCLAST;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Third Path Iconoclast: Whenever you cast a noncreature spell, create a 1/1 colorless Soldier artifact creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THIRD_PATH_ICONOCLAST,
        "Third Path Iconoclast",
        "{U}{R}",
        &["Human", "Monk"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(noncreature_spell()),
            vec![],
            Effect::create_tokens(token("bro", token_ids::SOLDIER_1_1_COLORLESS), 1),
        )
        .with_text("Whenever you cast a noncreature spell, create a 1/1 colorless Soldier artifact creature token."),
    )
}
