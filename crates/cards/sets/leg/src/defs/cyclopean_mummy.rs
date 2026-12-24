use crate::ids::CYCLOPEAN_MUMMY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Cyclopean Mummy: When this creature dies, exile it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CYCLOPEAN_MUMMY,
        "Cyclopean Mummy",
        "{1}{B}",
        &["Zombie"],
        2,
        1,
    )
    // `This` follows the card into the graveyard, and no further (400.7).
    .with_ability(
        Ability::when_dies(Effect::exile(Objects::This))
            .with_text("When this creature dies, exile it."),
    )
}
