use crate::helpers::*;
use crate::ids::RECKLESS_EMBERMAGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Reckless Embermage: {1}{R}: This creature deals 1 damage to any target and 1 damage to itself.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RECKLESS_EMBERMAGE,
        "Reckless Embermage",
        "{3}{R}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{R}")],
            vec![TargetSpec::any_target()],
            Effect::seq(vec![Effect::damage_at_once(
                Objects::This,
                vec![
                    (DamageTo::Target(0), Amount::Fixed(1)),
                    (
                        DamageTo::Each(ObjectFilter::attached_self()),
                        Amount::Fixed(1),
                    ),
                ],
            )]),
        )
        .with_text("{1}{R}: This creature deals 1 damage to any target and 1 damage to itself."),
    )
}
