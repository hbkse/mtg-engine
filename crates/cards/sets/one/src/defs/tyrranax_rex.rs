use crate::ids::TYRRANAX_REX;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Tyrranax Rex: This spell can't be countered.
// Trample, ward {4}, haste
// Toxic 4 (Players dealt combat damage by this creature also get four poison counters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TYRRANAX_REX,
        "Tyrranax Rex",
        "{4}{G}{G}{G}",
        &["Phyrexian", "Dinosaur"],
        8,
        8,
    )
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell().this(),
    )))
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::ward("{4}", 0))
    .with_keywords(&[Keyword::Haste])
    .with_ability(Ability::toxic(4))
}
