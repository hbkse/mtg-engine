use crate::ids::FRONTLINE_REBEL;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Frontline Rebel: This creature attacks each combat if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FRONTLINE_REBEL,
        "Frontline Rebel",
        "{2}{R}",
        &["Human", "Warrior"],
        3,
        3,
    )
    // Rule 508.1d: a requirement on attacking.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
}
