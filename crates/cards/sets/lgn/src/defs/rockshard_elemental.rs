use crate::ids::ROCKSHARD_ELEMENTAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Rockshard Elemental: Double strike (This creature deals both first-strike and regular combat damage.)
// Morph {4}{R}{R} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROCKSHARD_ELEMENTAL,
        "Rockshard Elemental",
        "{5}{R}{R}",
        &["Elemental"],
        4,
        3,
    )
    .with_keywords(&[Keyword::DoubleStrike])
    .with_ability(Ability::morph("{4}{R}{R}"))
}
