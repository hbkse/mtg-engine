use crate::ids::CROCANURA;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Crocanura: Reach
// Evolve
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CROCANURA,
        "Crocanura",
        "{2}{G}",
        &["Crocodile", "Frog"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(Ability::evolve())
}
