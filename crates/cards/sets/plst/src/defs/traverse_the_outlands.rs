use crate::helpers::*;
use crate::ids::TRAVERSE_THE_OUTLANDS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, CardDestination, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Traverse the Outlands: Search your library for up to X basic land cards, where X is the greatest power among creatures you control. Put those cards onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TRAVERSE_THE_OUTLANDS, "Traverse the Outlands", "{4}{G}").spell(
        vec![],
        Effect::Search {
            filter: ObjectFilter::basic_land_card_in_library(),
            max: Amount::Aggregate {
                over: Objects::Matching(creatures_you_control()),
                what: Aggregate::GreatestPower,
            },
            together: vec![],
            destination: CardDestination::BattlefieldTapped,
            shuffle: true,
        },
    )
}
