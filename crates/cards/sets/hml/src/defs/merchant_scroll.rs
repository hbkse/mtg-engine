use crate::ids::MERCHANT_SCROLL;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Merchant Scroll: Search your library for a blue instant card, reveal that card, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MERCHANT_SCROLL, "Merchant Scroll", "{1}{U}").spell(
        vec![],
        Effect::Search {
            shuffle: true,
            filter: ObjectFilter::card_in_library()
                .with_type(CardType::Instant)
                .color(Color::Blue),
            max: Amount::Fixed(1),
            together: vec![],
            destination: CardDestination::Hand,
        },
    )
}
