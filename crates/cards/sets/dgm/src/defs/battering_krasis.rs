use crate::ids::BATTERING_KRASIS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Battering Krasis: Trample
// Evolve
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BATTERING_KRASIS,
        "Battering Krasis",
        "{2}{G}",
        &["Shark", "Beast"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::evolve())
}
