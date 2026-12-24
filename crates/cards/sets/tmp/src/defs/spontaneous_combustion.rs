use crate::helpers::*;
use crate::ids::SPONTANEOUS_COMBUSTION;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Spontaneous Combustion: As an additional cost to cast this spell, sacrifice a creature.
// Spontaneous Combustion deals 3 damage to each creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        SPONTANEOUS_COMBUSTION,
        "Spontaneous Combustion",
        "{1}{B}{R}",
    )
    .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
        creatures_you_control(),
    )))
    .spell(
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(ObjectFilter::creature()),
            amount: Amount::Fixed(3),
        },
    )
}
