use crate::ids::MAP_THE_WASTES;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Map the Wastes: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle. Bolster 1. (Choose a creature with the least toughness among creatures you control and put a +1/+1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MAP_THE_WASTES, "Map the Wastes", "{2}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Search {
                shuffle: true,
                filter: ObjectFilter::basic_land_card_in_library(),
                max: Amount::Fixed(1),
                together: vec![],
                destination: CardDestination::BattlefieldTapped,
            },
            Effect::bolster(Amount::Fixed(1)),
        ]),
    )
}
