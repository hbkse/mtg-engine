use crate::helpers::*;
use crate::ids::HARVEST_SEASON;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Harvest Season: Search your library for up to X basic land cards, where X is the number of tapped creatures you control, put those cards onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HARVEST_SEASON, "Harvest Season", "{2}{G}").spell(
        vec![],
        Effect::Search {
            filter: ObjectFilter::basic_land_card_in_library(),
            max: count(creatures_you_control().tapped(true)),
            together: vec![],
            destination: CardDestination::BattlefieldTapped,
            shuffle: true,
        },
    )
}
