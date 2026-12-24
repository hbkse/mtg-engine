use crate::ids::MAGE_RING_BULLY;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Mage-Ring Bully: Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// This creature attacks each combat if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAGE_RING_BULLY,
        "Mage-Ring Bully",
        "{1}{R}",
        &["Human", "Warrior"],
        2,
        2,
    )
    .with_ability(Ability::prowess())
    // Rule 508.1d: a requirement on attacking.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
}
