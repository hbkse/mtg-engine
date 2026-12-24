use crate::ids::VALLEY_DASHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Valley Dasher: Haste
// This creature attacks each combat if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VALLEY_DASHER,
        "Valley Dasher",
        "{1}{R}",
        &["Human", "Berserker"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
}
