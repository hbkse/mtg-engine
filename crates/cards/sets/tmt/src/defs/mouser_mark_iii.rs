use crate::helpers::*;
use crate::ids::MOUSER_MARK_III;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Mouser Mark III: This creature can't attack unless you control another artifact.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOUSER_MARK_III,
        "Mouser Mark III",
        "{1}{U/R}",
        &["Robot"],
        2,
        3,
    )
    .also_type(CardType::Artifact)
    // Rule 508.1c: "can't attack unless ..." is a restriction while the
    // condition doesn't hold.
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
