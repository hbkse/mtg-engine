use crate::helpers::*;
use crate::ids::RAZORKIN_HORDECALLER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Razorkin Hordecaller: Haste
// Whenever you attack, create a 1/1 red Gremlin creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAZORKIN_HORDECALLER,
        "Razorkin Hordecaller",
        "{4}{R}",
        &["Human", "Clown", "Berserker"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::attack(Who::You, 1),
            vec![],
            Effect::create_tokens(token("dsk", token_ids::GREMLIN_1_1_RED), 1),
        )
        .with_text("Whenever you attack, create a 1/1 red Gremlin creature token."),
    )
}
