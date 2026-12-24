use crate::ids::LUMBERING_SATYR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Lumbering Satyr: All creatures have forestwalk. (They can't be blocked as long as defending player controls a Forest.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LUMBERING_SATYR,
        "Lumbering Satyr",
        "{2}{G}{G}",
        &["Satyr", "Beast"],
        5,
        4,
    )
    .with_ability(Ability::grant(
        ObjectFilter::creature(),
        Keyword::Forestwalk,
    ))
}
