use crate::ids::THOUGHT_NIBBLER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;

// Thought Nibbler: Flying
// Your maximum hand size is reduced by two.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THOUGHT_NIBBLER, "Thought Nibbler", "{U}", &["Beast"], 1, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::Static(StaticAbility::MaximumHandSizeChange(
            Amount::Fixed(-2),
        )))
}
