use crate::helpers::*;
use crate::ids::DEMONIC_COUNSEL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Demonic Counsel: Search your library for a Demon card, reveal it, put it into your hand, then shuffle.
// Delirium — If there are four or more card types among cards in your graveyard, instead search your library for any card, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    let search = |filter: ObjectFilter| Effect::Search {
        shuffle: true,
        filter,
        max: Amount::Fixed(1),
        together: vec![],
        destination: CardDestination::Hand,
    };
    CardDefinition::sorcery(DEMONIC_COUNSEL, "Demonic Counsel", "{1}{B}").spell(
        vec![],
        Effect::if_else(
            delirium(),
            search(ObjectFilter::card_in_library()),
            search(ObjectFilter::card_in_library().subtype("Demon")),
        ),
    )
}
