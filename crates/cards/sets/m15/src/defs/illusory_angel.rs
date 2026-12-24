use crate::ids::ILLUSORY_ANGEL;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::target::ObjectFilter;

// Illusory Angel: Cast this spell only if you've cast another spell this turn.
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ILLUSORY_ANGEL,
        "Illusory Angel",
        "{2}{U}",
        &["Angel", "Illusion"],
        4,
        4,
    )
    // Rule 601.3: checked as it's cast, before this spell counts.
    .with_ability(Ability::CastOnly(Condition::AmountAtLeast {
        amount: Amount::spells_cast_this_turn(ObjectFilter::spell()),
        n: 1,
    }))
    .with_keywords(&[Flying])
}
