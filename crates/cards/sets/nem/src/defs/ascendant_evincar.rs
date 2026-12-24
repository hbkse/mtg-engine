use crate::ids::ASCENDANT_EVINCAR;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color::Black;
use mtg_engine_core::target::ObjectFilter;

// Ascendant Evincar: Flying (This creature can't be blocked except by creatures with flying or reach.)
// Other black creatures get +1/+1.
// Nonblack creatures get -1/-1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ASCENDANT_EVINCAR,
        "Ascendant Evincar",
        "{4}{B}{B}",
        &["Phyrexian", "Vampire", "Noble"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(Ability::anthem(
        ObjectFilter::creature().color(Black).other(),
        1,
        1,
    ))
    .with_ability(Ability::anthem(
        ObjectFilter::creature().not_color(Black),
        -1,
        -1,
    ))
}
