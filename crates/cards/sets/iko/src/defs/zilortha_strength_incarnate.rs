use crate::helpers::*;
use crate::ids::ZILORTHA_STRENGTH_INCARNATE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Zilortha, Strength Incarnate: Trample
// Lethal damage dealt to creatures you control is determined by their power rather than their toughness.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZILORTHA_STRENGTH_INCARNATE,
        "Zilortha, Strength Incarnate",
        "{3}{R}{G}",
        &["Dinosaur"],
        7,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample])
    // Rules 120.6 / 704.5g / 702.19b.
    .with_ability(Ability::Static(StaticAbility::LethalDamageByPower {
        filter: creatures_you_control(),
    }))
}
