use crate::ids::BRONTOTHERIUM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Brontotherium: Trample
// Provoke (Whenever this creature attacks, you may have target creature defending player controls untap and block it if able.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRONTOTHERIUM,
        "Brontotherium",
        "{4}{G}{G}",
        &["Beast"],
        5,
        3,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::provoke())
}
