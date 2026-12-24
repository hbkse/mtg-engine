use crate::helpers::*;
use crate::ids::CELEBRATE_THE_HARVEST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, CardDestination, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Celebrate the Harvest: Search your library for up to X basic land cards, where X is the number of different powers among creatures you control. Put those cards onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CELEBRATE_THE_HARVEST, "Celebrate the Harvest", "{3}{G}").spell(
        vec![],
        Effect::Search {
            filter: ObjectFilter::basic_land_card_in_library(),
            max: Amount::Aggregate {
                over: Objects::Matching(creatures_you_control()),
                what: Aggregate::DistinctPowers,
            },
            together: vec![],
            destination: CardDestination::BattlefieldTapped,
            shuffle: true,
        },
    )
}
