use crate::helpers::*;
use crate::ids::WILD_RESEARCH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Wild Research: {1}{W}: Search your library for an enchantment card and reveal that card. Put it into your hand, then discard a card at random. Then shuffle.
// {1}{U}: Search your library for an instant card and reveal that card. Put it into your hand, then discard a card at random. Then shuffle.
pub fn card() -> CardDefinition {
    let tutor = |cost: &str, card_type: CardType, text: &str| {
        Ability::activated(
            vec![mana(cost)],
            vec![],
            Effect::seq(vec![
                Effect::Search {
                    shuffle: false,
                    filter: ObjectFilter::card_in_library().with_type(card_type),
                    max: Amount::Fixed(1),
                    together: vec![],
                    destination: CardDestination::Hand,
                },
                Effect::DiscardAtRandom {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(1),
                },
                Effect::Shuffle {
                    player: PlayerRef::Controller,
                },
            ]),
        )
        .with_text(text)
    };
    CardDefinition::enchantment(WILD_RESEARCH, "Wild Research", "{2}{R}")
        .with_ability(tutor("{1}{W}", CardType::Enchantment, "{1}{W}: Search your library for an enchantment card and reveal that card. Put it into your hand, then discard a card at random. Then shuffle."))
        .with_ability(tutor("{1}{U}", CardType::Instant, "{1}{U}: Search your library for an instant card and reveal that card. Put it into your hand, then discard a card at random. Then shuffle."))
}
