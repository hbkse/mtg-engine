use crate::ids::FLAMEBORN_HELLION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Flameborn Hellion: Haste
// This creature attacks each combat if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLAMEBORN_HELLION,
        "Flameborn Hellion",
        "{5}{R}",
        &["Hellion"],
        5,
        4,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
}
