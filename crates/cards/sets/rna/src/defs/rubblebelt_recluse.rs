use crate::ids::RUBBLEBELT_RECLUSE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Rubblebelt Recluse: This creature attacks each combat if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RUBBLEBELT_RECLUSE,
        "Rubblebelt Recluse",
        "{4}{R}",
        &["Ogre", "Berserker"],
        6,
        5,
    )
    // Rule 508.1d: a requirement on attacking.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
}
