use crate::helpers::*;
use crate::ids::STEELCLAD_SERPENT;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Steelclad Serpent: This creature can't attack unless you control another artifact.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STEELCLAD_SERPENT,
        "Steelclad Serpent",
        "{5}{U}",
        &["Serpent"],
        4,
        5,
    )
    .also_type(CardType::Artifact)
    // Rule 508.1c: a restriction while the condition doesn't hold.
    .with_ability(Ability::as_long_as(
        Condition::Not(Box::new(control_at_least(
            ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .other(),
            1,
        ))),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantAttack,
        },
    ))
}
