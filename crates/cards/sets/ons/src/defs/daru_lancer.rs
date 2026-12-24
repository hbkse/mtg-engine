use crate::ids::DARU_LANCER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Daru Lancer: First strike
// Morph {2}{W}{W} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DARU_LANCER,
        "Daru Lancer",
        "{4}{W}{W}",
        &["Human", "Soldier"],
        3,
        4,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(Ability::morph("{2}{W}{W}"))
}
