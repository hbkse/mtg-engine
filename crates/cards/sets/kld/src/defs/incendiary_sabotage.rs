use crate::ids::INCENDIARY_SABOTAGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Incendiary Sabotage: As an additional cost to cast this spell, sacrifice an artifact.
// Incendiary Sabotage deals 3 damage to each creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(INCENDIARY_SABOTAGE, "Incendiary Sabotage", "{2}{R}{R}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            ObjectFilter::permanent().with_type(CardType::Artifact),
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
