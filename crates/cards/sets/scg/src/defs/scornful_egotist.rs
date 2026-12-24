use crate::ids::SCORNFUL_EGOTIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Scornful Egotist: Morph {U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCORNFUL_EGOTIST,
        "Scornful Egotist",
        "{7}{U}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(Ability::morph("{U}"))
}
