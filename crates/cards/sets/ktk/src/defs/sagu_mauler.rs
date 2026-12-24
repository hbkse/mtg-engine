use crate::ids::SAGU_MAULER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Sagu Mauler: Trample, hexproof
// Morph {3}{G}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SAGU_MAULER, "Sagu Mauler", "{4}{G}{U}", &["Beast"], 6, 6)
        .with_keywords(&[Keyword::Trample, Keyword::Hexproof])
        .with_ability(Ability::morph("{3}{G}{U}"))
}
