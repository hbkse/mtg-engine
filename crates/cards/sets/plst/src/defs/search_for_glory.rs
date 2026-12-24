use crate::ids::SEARCH_FOR_GLORY;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Search for Glory: Search your library for a snow permanent card, a legendary card, or a Saga card, reveal it, put it into your hand, then shuffle. You gain 1 life for each {S} spent to cast this spell. ({S} is mana from a snow source.)
pub fn card() -> CardDefinition {
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    CardDefinition::sorcery(SEARCH_FOR_GLORY, "Search for Glory", "{2}{W}")
        .with_supertype(Supertype::Snow)
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::Search {
                    shuffle: true,
                    filter: ObjectFilter::card_in_library().any_of(vec![
                        any().supertype(Supertype::Snow).any_type(&[
                            CardType::Artifact,
                            CardType::Creature,
                            CardType::Enchantment,
                            CardType::Land,
                            CardType::Planeswalker,
                            CardType::Battle,
                        ]),
                        any().supertype(Supertype::Legendary),
                        any().subtype("Saga"),
                    ]),
                    max: Amount::Fixed(1),
                    together: vec![],
                    destination: CardDestination::Hand,
                },
                // Rule 107.4h: the mana from snow sources that paid it.
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::SnowManaSpentToCast,
                    },
                },
            ]),
        )
}
