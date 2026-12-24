use crate::ids::FABRICATE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Fabricate: Search your library for an artifact card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FABRICATE, "Fabricate", "{2}{U}").spell(
        vec![],
        Effect::Search {
            shuffle: true,
            filter: ObjectFilter::card_in_library().with_type(CardType::Artifact),
            max: Amount::Fixed(1),
            together: vec![],
            destination: CardDestination::Hand,
        },
    )
}
