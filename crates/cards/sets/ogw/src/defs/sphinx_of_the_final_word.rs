use crate::ids::SPHINX_OF_THE_FINAL_WORD;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::target::ObjectFilter;

// Sphinx of the Final Word: This spell can't be countered. Flying. Hexproof. Instant and sorcery spells you control can't be countered.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPHINX_OF_THE_FINAL_WORD,
        "Sphinx of the Final Word",
        "{5}{U}{U}",
        &["Sphinx"],
        5,
        5,
    )
    .with_keywords(&[Flying, Hexproof])
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell().this(),
    )))
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell()
            .you_control()
            .any_type(&[Instant, Sorcery]),
    )))
}
