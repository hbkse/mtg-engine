use crate::ids::THREE_DREAMS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::{ObjectFilter, Together};

// Three Dreams: Search your library for up to three Aura cards with different names, reveal them, put them into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(THREE_DREAMS, "Three Dreams", "{4}{W}").spell(
        vec![],
        Effect::Search {
            shuffle: true,
            filter: ObjectFilter::card_in_library().subtype("Aura"),
            max: Amount::Fixed(3),
            together: vec![Together::DifferentNames],
            destination: CardDestination::Hand,
        },
    )
}
