use crate::ids::THOUGHT_DEVOURER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;

// Thought Devourer: Flying
// Your maximum hand size is reduced by four.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THOUGHT_DEVOURER,
        "Thought Devourer",
        "{2}{U}{U}",
        &["Beast"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::MaximumHandSizeChange(
        Amount::Fixed(-4),
    )))
}
