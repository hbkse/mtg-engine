use crate::ids::TILONALLIS_CROWN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Tilonalli's Crown: Enchant creature
// When this Aura enters, it deals 1 damage to enchanted creature.
// Enchanted creature gets +3/+0 and has trample.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        TILONALLIS_CROWN,
        "Tilonalli's Crown",
        "{1}{R}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::when_enters(Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(ObjectFilter::attached()),
            amount: Amount::Fixed(1),
        })
        .with_text("When this Aura enters, it deals 1 damage to enchanted creature."),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 0))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Trample))
}
