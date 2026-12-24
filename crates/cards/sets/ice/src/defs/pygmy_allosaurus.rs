use crate::ids::PYGMY_ALLOSAURUS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Pygmy Allosaurus: Swampwalk (This creature can't be blocked as long as defending player controls a Swamp.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PYGMY_ALLOSAURUS,
        "Pygmy Allosaurus",
        "{2}{G}",
        &["Dinosaur"],
        2,
        2,
    )
    .with_ability(Ability::landwalk_of_type("Swamp"))
}
