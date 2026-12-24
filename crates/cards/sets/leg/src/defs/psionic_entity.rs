use crate::ids::PSIONIC_ENTITY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Psionic Entity: {T}: This creature deals 2 damage to any target and 3 damage to itself.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PSIONIC_ENTITY,
        "Psionic Entity",
        "{4}{U}",
        &["Illusion"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::seq(vec![Effect::damage_at_once(
                Objects::This,
                vec![
                    (DamageTo::Target(0), Amount::Fixed(2)),
                    (
                        DamageTo::Each(ObjectFilter::attached_self()),
                        Amount::Fixed(3),
                    ),
                ],
            )]),
        )
        .with_text("{T}: This creature deals 2 damage to any target and 3 damage to itself."),
    )
}
