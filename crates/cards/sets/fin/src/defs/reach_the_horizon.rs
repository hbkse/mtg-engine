use crate::ids::REACH_THE_HORIZON;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Together};

// Reach the Horizon: Search your library for up to two basic land cards and/or Town cards with different names, put them onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    CardDefinition::sorcery(REACH_THE_HORIZON, "Reach the Horizon", "{3}{G}").spell(
        vec![],
        Effect::Search {
            shuffle: true,
            filter: ObjectFilter::card_in_library().any_of(vec![
                any().with_type(CardType::Land).supertype(Supertype::Basic),
                any().subtype("Town"),
            ]),
            max: Amount::Fixed(2),
            together: vec![Together::DifferentNames],
            destination: CardDestination::BattlefieldTapped,
        },
    )
}
