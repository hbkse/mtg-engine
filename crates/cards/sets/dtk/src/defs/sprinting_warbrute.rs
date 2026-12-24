use crate::ids::SPRINTING_WARBRUTE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Sprinting Warbrute: This creature attacks each combat if able.
// Dash {3}{R} (You may cast this spell for its dash cost. If you do, it gains haste, and it's returned from the battlefield to its owner's hand at the beginning of the next end step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPRINTING_WARBRUTE,
        "Sprinting Warbrute",
        "{4}{R}",
        &["Ogre", "Berserker"],
        5,
        4,
    )
    // Rule 508.1d: a requirement on attacking.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
    .dash("{3}{R}")
}
