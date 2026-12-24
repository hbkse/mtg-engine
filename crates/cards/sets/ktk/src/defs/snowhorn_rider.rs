use crate::ids::SNOWHORN_RIDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Snowhorn Rider: Trample
// Morph {2}{G}{U}{R} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SNOWHORN_RIDER,
        "Snowhorn Rider",
        "{3}{G}{U}{R}",
        &["Human", "Warrior"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::morph("{2}{G}{U}{R}"))
}
