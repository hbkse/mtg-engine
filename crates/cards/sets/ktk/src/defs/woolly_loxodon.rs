use crate::ids::WOOLLY_LOXODON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Woolly Loxodon: Morph {5}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WOOLLY_LOXODON,
        "Woolly Loxodon",
        "{5}{G}{G}",
        &["Elephant", "Warrior"],
        6,
        7,
    )
    .with_ability(Ability::morph("{5}{G}"))
}
