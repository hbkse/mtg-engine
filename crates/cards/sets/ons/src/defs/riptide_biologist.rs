use crate::helpers::*;
use crate::ids::RIPTIDE_BIOLOGIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Riptide Biologist: Protection from Beasts
// Morph {2}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIPTIDE_BIOLOGIST,
        "Riptide Biologist",
        "{1}{U}",
        &["Human", "Wizard"],
        1,
        2,
    )
    .with_ability(Ability::ProtectionFrom(any_of_type("Beast")))
    .with_ability(Ability::morph("{2}{U}"))
}
