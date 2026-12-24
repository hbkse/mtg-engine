use crate::helpers::*;
use crate::ids::NEW_FRONTIERS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// New Frontiers: Each player may search their library for up to X basic land cards and put them onto the battlefield tapped. Then each player who searched their library this way shuffles.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(NEW_FRONTIERS, "New Frontiers", "{X}{G}")
        // A search declined doesn't shuffle.
        .spell(
            vec![],
            Effect::each_player_may_find(
                PlayerRef::EachPlayer,
                None,
                Effect::Search {
                    filter: ObjectFilter::basic_land_card_in_library(),
                    max: Amount::X,
                    together: vec![],
                    destination: CardDestination::BattlefieldTapped,
                    shuffle: true,
                },
            ),
        )
}
