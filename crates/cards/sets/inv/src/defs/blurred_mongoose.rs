use crate::ids::BLURRED_MONGOOSE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Blurred Mongoose: This spell can't be countered.
// Shroud
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLURRED_MONGOOSE,
        "Blurred Mongoose",
        "{1}{G}",
        &["Mongoose"],
        2,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell().this(),
    )))
    .with_keywords(&[Keyword::Shroud])
}
