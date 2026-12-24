use crate::ids::SIGILED_BEHEMOTH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Sigiled Behemoth: Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIGILED_BEHEMOTH,
        "Sigiled Behemoth",
        "{4}{G}{W}",
        &["Beast"],
        5,
        4,
    )
    .with_ability(Ability::exalted())
}
