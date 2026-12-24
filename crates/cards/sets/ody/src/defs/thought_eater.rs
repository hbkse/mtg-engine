use crate::ids::THOUGHT_EATER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;

// Thought Eater: Flying
// Your maximum hand size is reduced by three.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THOUGHT_EATER, "Thought Eater", "{1}{U}", &["Beast"], 2, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::Static(StaticAbility::MaximumHandSizeChange(
            Amount::Fixed(-3),
        )))
}
