use crate::ids::WITNESS_OF_THE_AGES;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Witness of the Ages: Morph {5} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WITNESS_OF_THE_AGES,
        "Witness of the Ages",
        "{6}",
        &["Golem"],
        4,
        4,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::morph("{5}"))
}
