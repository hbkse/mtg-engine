use crate::ids::NATURES_LORE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Nature's Lore: Search your library for a Forest card, put that card onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(NATURES_LORE, "Nature's Lore", "{1}{G}").spell(
        vec![],
        Effect::Search {
            shuffle: true,
            filter: ObjectFilter::card_in_library().subtype("Forest"),
            max: Amount::Fixed(1),
            together: vec![],
            destination: CardDestination::Battlefield,
        },
    )
}
