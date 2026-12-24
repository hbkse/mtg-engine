use crate::helpers::*;
use crate::ids::IZZET_STATICASTER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Izzet Staticaster: Flash
// Haste
// {T}: This creature deals 1 damage to target creature and each other creature with the same name as that creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IZZET_STATICASTER,
        "Izzet Staticaster",
        "{1}{U}{R}",
        &["Human", "Wizard"],
        0,
        3,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Haste])
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            // Rule 120.4d: all at once.
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(target_or_namesake(ObjectFilter::creature())),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("{T}: This creature deals 1 damage to target creature and each other creature with the same name as that creature."),
    )
}
