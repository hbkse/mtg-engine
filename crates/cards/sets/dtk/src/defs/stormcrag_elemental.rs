use crate::ids::STORMCRAG_ELEMENTAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Stormcrag Elemental: Trample
// Megamorph {4}{R}{R} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its megamorph cost and put a +1/+1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STORMCRAG_ELEMENTAL,
        "Stormcrag Elemental",
        "{5}{R}",
        &["Elemental"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::megamorph("{4}{R}{R}"))
}
