use crate::ids::IMPETUOUS_SUNCHASER;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Impetuous Sunchaser: Flying, haste
// This creature attacks each combat if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IMPETUOUS_SUNCHASER,
        "Impetuous Sunchaser",
        "{1}{R}",
        &["Human", "Soldier"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Haste])
    // Rule 508.1d: a requirement on attacking.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
}
