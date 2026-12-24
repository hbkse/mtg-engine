use crate::ids::EVIL_EYE_OF_ORMS_BY_GORE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Evil Eye of Orms-by-Gore: Non-Eye creatures you control can't attack.
// This creature can't be blocked except by Walls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EVIL_EYE_OF_ORMS_BY_GORE,
        "Evil Eye of Orms-by-Gore",
        "{4}{B}",
        &["Eye"],
        3,
        6,
    )
    // Rule 508.1c: a restriction on attacking.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::creature().you_control().not_subtype("Eye"),
        restriction: Restriction::CantAttack,
    }))
    // Rule 509.1b: a restriction on which creatures may block it.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().not_subtype("Wall")),
    }))
}
