use crate::ids::WIREWOOD_GUARDIAN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Wirewood Guardian: Forestcycling {2} ({2}, Discard this card: Search your library for a Forest card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WIREWOOD_GUARDIAN,
        "Wirewood Guardian",
        "{5}{G}{G}",
        &["Elf", "Mutant"],
        6,
        6,
    )
    .with_ability(Ability::typecycling("Forest", "{2}"))
}
