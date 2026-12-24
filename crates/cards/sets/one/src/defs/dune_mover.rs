use crate::ids::DUNE_MOVER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Dune Mover: Toxic 1 (Players dealt combat damage by this creature also get a poison counter.)
// When this creature enters, you may search your library for a basic land card, reveal it, then shuffle and put that card on top.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DUNE_MOVER,
        "Dune Mover",
        "{2}",
        &["Phyrexian", "Golem"],
        2,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::toxic(1))
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::search_library(
                ObjectFilter::basic_land_card_in_library(),
                1,
                CardDestination::TopOfLibrary,
            )),
        })
        .with_text("When this creature enters, you may search your library for a basic land card, reveal it, then shuffle and put that card on top."),
    )
}
