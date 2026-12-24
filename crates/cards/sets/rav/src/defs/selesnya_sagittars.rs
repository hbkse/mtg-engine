use crate::ids::SELESNYA_SAGITTARS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Selesnya Sagittars: Reach (This creature can block creatures with flying.)
// This creature can block an additional creature each combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SELESNYA_SAGITTARS,
        "Selesnya Sagittars",
        "{3}{G}{W}",
        &["Elf", "Archer"],
        2,
        5,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::block_additional(1),
    }))
}
