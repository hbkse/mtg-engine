use crate::ids::SHORELINE_RANGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Shoreline Ranger: Flying
// Islandcycling {2} ({2}, Discard this card: Search your library for an Island card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHORELINE_RANGER,
        "Shoreline Ranger",
        "{5}{U}",
        &["Bird", "Soldier", "Ranger"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::typecycling("Island", "{2}"))
}
