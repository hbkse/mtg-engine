use crate::ids::DRAGON_MOOSE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Dragon Moose: Haste (This creature can attack and {T} as soon as it comes under your control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRAGON_MOOSE,
        "Dragon Moose",
        "{3}{R}",
        &["Dragon", "Elk"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Haste])
}
