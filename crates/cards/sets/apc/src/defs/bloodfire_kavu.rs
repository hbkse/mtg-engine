use crate::helpers::*;
use crate::ids::BLOODFIRE_KAVU;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Bloodfire Kavu: {R}, Sacrifice this creature: It deals 2 damage to each creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOODFIRE_KAVU,
        "Bloodfire Kavu",
        "{2}{R}{R}",
        &["Kavu"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}"), Cost::SacrificeThis],
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature()),
                amount: Amount::Fixed(2),
            },
        )
        .with_text("{R}, Sacrifice this creature: It deals 2 damage to each creature."),
    )
}
