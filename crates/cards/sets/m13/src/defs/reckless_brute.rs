use crate::ids::RECKLESS_BRUTE;
use mtg_engine_core::ability::{Ability, Keyword::*, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Reckless Brute: Haste (This creature can attack and {T} as soon as it comes under your control.)
// This creature attacks each combat if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RECKLESS_BRUTE,
        "Reckless Brute",
        "{2}{R}",
        &["Ogre", "Warrior"],
        3,
        1,
    )
    .with_keywords(&[Haste])
    // Rule 508.1d: a requirement on attacking.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
}
