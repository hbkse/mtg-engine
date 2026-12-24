use crate::ids::RELENTLESS_RAPTOR;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Relentless Raptor: Vigilance
// This creature attacks or blocks each combat if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RELENTLESS_RAPTOR,
        "Relentless Raptor",
        "{R}{W}",
        &["Dinosaur"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::BlocksIfAble,
    }))
}
