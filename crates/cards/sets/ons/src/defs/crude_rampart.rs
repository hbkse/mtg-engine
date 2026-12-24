use crate::ids::CRUDE_RAMPART;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Crude Rampart: Defender (This creature can't attack.)
// Morph {4}{W} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(CRUDE_RAMPART, "Crude Rampart", "{3}{W}", &["Wall"], 4, 5)
        .with_keywords(&[Keyword::Defender])
        .with_ability(Ability::morph("{4}{W}"))
}
