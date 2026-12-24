use crate::ids::BLOODSHOT_TRAINEE;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Bloodshot Trainee: {T}: This creature deals 4 damage to target creature. Activate only if this creature's power is 4 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOODSHOT_TRAINEE,
        "Bloodshot Trainee",
        "{3}{R}",
        &["Goblin", "Warrior"],
        2,
        3,
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::AmountAtLeast {
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                },
                n: 4,
            }),
            ..ActivatedAbility::new(
                vec![Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::damage(4, 0),
            )
        })
        .with_text("{T}: This creature deals 4 damage to target creature. Activate only if this creature's power is 4 or greater."),
    )
}
