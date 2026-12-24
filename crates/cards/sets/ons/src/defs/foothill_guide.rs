use crate::helpers::*;
use crate::ids::FOOTHILL_GUIDE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Foothill Guide: Protection from Goblins
// Morph {W} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FOOTHILL_GUIDE,
        "Foothill Guide",
        "{W}",
        &["Human", "Cleric"],
        1,
        1,
    )
    .with_ability(Ability::ProtectionFrom(any_of_type("Goblin")))
    .with_ability(Ability::morph("{W}"))
}
