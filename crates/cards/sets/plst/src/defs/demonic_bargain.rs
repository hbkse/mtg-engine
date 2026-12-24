use crate::ids::DEMONIC_BARGAIN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Demonic Bargain: Exile the top thirteen cards of your library, then search your library for a card. Put that card into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEMONIC_BARGAIN, "Demonic Bargain", "{2}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::exile(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::Fixed(13)),
            }),
            Effect::search_library(ObjectFilter::card_in_library(), 1, CardDestination::Hand),
        ]),
    )
}
