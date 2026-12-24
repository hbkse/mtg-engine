use crate::ids::GLACIAL_STALKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Glacial Stalker: Morph {4}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLACIAL_STALKER,
        "Glacial Stalker",
        "{5}{U}",
        &["Elemental"],
        4,
        5,
    )
    .with_ability(Ability::morph("{4}{U}"))
}
