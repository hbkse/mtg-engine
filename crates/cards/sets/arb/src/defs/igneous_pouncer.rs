use crate::ids::IGNEOUS_POUNCER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Igneous Pouncer: Haste
// Swampcycling {2}, mountaincycling {2} ({2}, Discard this card: Search your library for a Swamp or Mountain card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IGNEOUS_POUNCER,
        "Igneous Pouncer",
        "{4}{B}{R}",
        &["Elemental"],
        5,
        1,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(Ability::typecycling("Swamp", "{2}"))
    .with_ability(Ability::typecycling("Mountain", "{2}"))
}
