use crate::ids::SYLVAN_SCRYING;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Sylvan Scrying: Search your library for a land card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SYLVAN_SCRYING, "Sylvan Scrying", "{1}{G}").spell(
        vec![],
        Effect::Search {
            shuffle: true,
            filter: ObjectFilter::card_in_library().with_type(CardType::Land),
            max: Amount::Fixed(1),
            together: vec![],
            destination: CardDestination::Hand,
        },
    )
}
