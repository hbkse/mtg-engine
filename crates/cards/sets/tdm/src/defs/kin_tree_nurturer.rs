use crate::ids::KIN_TREE_NURTURER;
use mtg_engine_core::ability::{Ability, Keyword::Lifelink};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Kin-Tree Nurturer: Lifelink
// When this creature enters, it endures 1. (Put a +1/+1 counter on it or create a 1/1 white Spirit creature token.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KIN_TREE_NURTURER,
        "Kin-Tree Nurturer",
        "{2}{B}",
        &["Human", "Druid"],
        2,
        1,
    )
    .with_keywords(&[Lifelink])
    .with_ability(
        Ability::when_enters(Effect::endure(Objects::This, Amount::Fixed(1)))
            .with_text("When this creature enters, it endures 1."),
    )
}
