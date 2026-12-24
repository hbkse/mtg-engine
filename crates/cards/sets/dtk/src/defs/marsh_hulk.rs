use crate::ids::MARSH_HULK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Marsh Hulk: Megamorph {6}{B} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its megamorph cost and put a +1/+1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARSH_HULK,
        "Marsh Hulk",
        "{4}{B}{B}",
        &["Zombie", "Ogre"],
        4,
        6,
    )
    .with_ability(Ability::megamorph("{6}{B}"))
}
