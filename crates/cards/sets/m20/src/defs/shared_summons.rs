use crate::ids::SHARED_SUMMONS;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::{ObjectFilter, Together};

// Shared Summons: Search your library for up to two creature cards with different names, reveal them, put them into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SHARED_SUMMONS, "Shared Summons", "{3}{G}{G}").spell(
        vec![],
        Effect::Search {
            shuffle: true,
            filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
            max: Amount::Fixed(2),
            together: vec![Together::DifferentNames],
            destination: CardDestination::Hand,
        },
    )
}
