use crate::ids::AKRASAN_SQUIRE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Akrasan Squire: Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AKRASAN_SQUIRE,
        "Akrasan Squire",
        "{W}",
        &["Human", "Soldier"],
        1,
        1,
    )
    .with_ability(Ability::exalted())
}
