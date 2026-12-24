use crate::ids::RAGING_SWORDTOOTH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Raging Swordtooth: Trample
// When this creature enters, it deals 1 damage to each other creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAGING_SWORDTOOTH,
        "Raging Swordtooth",
        "{3}{R}{G}",
        &["Dinosaur"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::when_enters(Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(ObjectFilter::creature().other()),
            amount: Amount::Fixed(1),
        })
        .with_text("When this creature enters, it deals 1 damage to each other creature."),
    )
}
