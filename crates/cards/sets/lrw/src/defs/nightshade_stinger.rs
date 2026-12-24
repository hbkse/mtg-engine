use crate::ids::NIGHTSHADE_STINGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Nightshade Stinger: Flying
// This creature can't block.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIGHTSHADE_STINGER,
        "Nightshade Stinger",
        "{B}",
        &["Faerie", "Rogue"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
}
