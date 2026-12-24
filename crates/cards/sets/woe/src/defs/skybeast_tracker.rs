use crate::helpers::*;
use crate::ids::SKYBEAST_TRACKER;
use crate::token_ids;
use mtg_engine_core::ability::Keyword::Reach;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Skybeast Tracker: Reach
// Whenever you cast a spell with mana value 5 or greater, create a Food token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKYBEAST_TRACKER,
        "Skybeast Tracker",
        "{3}{G}",
        &["Giant", "Archer"],
        2,
        4,
    )
    .with_keywords(&[Reach])
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().min_mana_value(5)),
            vec![],
            Effect::create_tokens(token("woe", token_ids::FOOD), 1),
        )
        .with_text("Whenever you cast a spell with mana value 5 or greater, create a Food token."),
    )
}
