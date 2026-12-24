use crate::ids::WEIRD_HARVEST;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Weird Harvest: Each player may search their library for up to X creature cards, reveal those cards, put them into their hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WEIRD_HARVEST, "Weird Harvest", "{X}{G}{G}").spell(
        vec![],
        Effect::each_player_may_find(
            PlayerRef::EachPlayer,
            None,
            Effect::Search {
                filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                max: Amount::X,
                together: vec![],
                destination: CardDestination::Hand,
                shuffle: true,
            },
        ),
    )
}
