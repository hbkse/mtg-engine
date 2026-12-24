use crate::ids::GREENHILT_TRAINEE;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Greenhilt Trainee: {T}: Target creature gets +4/+4 until end of turn. Activate only if this creature's power is 4 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GREENHILT_TRAINEE,
        "Greenhilt Trainee",
        "{3}{G}",
        &["Elf", "Warrior"],
        2,
        3,
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::creature().min_power(4),
            }),
            ..ActivatedAbility::new(
                vec![Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::pump(0, 4, 4),
            )
        })
        .with_text("{T}: Target creature gets +4/+4 until end of turn. Activate only if this creature's power is 4 or greater."),
    )
}
