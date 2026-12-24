use crate::ids::PUTRID_RAPTOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Putrid Raptor: Morph—Discard a Zombie card. (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PUTRID_RAPTOR,
        "Putrid Raptor",
        "{4}{B}{B}",
        &["Zombie", "Dinosaur", "Beast"],
        4,
        4,
    )
    .with_ability(Ability::morph_with(vec![Cost::DiscardMatching(
        ObjectFilter::card_in_hand().subtype("Zombie"),
    )]))
}
