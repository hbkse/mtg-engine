use crate::ids::KRUMAR_BOND_KIN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Krumar Bond-Kin: Morph {4}{B} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KRUMAR_BOND_KIN,
        "Krumar Bond-Kin",
        "{3}{B}{B}",
        &["Orc", "Warrior"],
        5,
        3,
    )
    .with_ability(Ability::morph("{4}{B}"))
}
