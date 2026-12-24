use crate::helpers::*;
use crate::ids::WOJEK_EMBERMAGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wojek Embermage: Radiance — {T}: This creature deals 1 damage to target creature and each other creature that shares a color with it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WOJEK_EMBERMAGE,
        "Wojek Embermage",
        "{3}{R}",
        &["Human", "Wizard"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(radiance(ObjectFilter::creature())),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("Radiance — {T}: This creature deals 1 damage to target creature and each other creature that shares a color with it."),
    )
}
