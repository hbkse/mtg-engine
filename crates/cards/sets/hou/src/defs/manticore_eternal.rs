use crate::ids::MANTICORE_ETERNAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;
// Afflict 3 (Whenever this creature becomes blocked, defending player loses 3 life.)
// This creature attacks each combat if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MANTICORE_ETERNAL,
        "Manticore Eternal",
        "{3}{R}{R}",
        &["Zombie", "Manticore"],
        5,
        4,
    )
    .with_ability(Ability::afflict(3))
    // Rule 508.1d: a requirement on attacking.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
}
