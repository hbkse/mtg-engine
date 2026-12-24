use crate::helpers::*;
use crate::ids::COLLECTIVE_VOYAGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Collective Voyage: Join forces — Starting with you, each player may pay any amount of mana. Each player searches their library for up to X basic land cards, where X is the total amount of mana paid this way, puts them onto the battlefield tapped, then shuffles.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(COLLECTIVE_VOYAGE, "Collective Voyage", "{G}").spell(
        vec![],
        Effect::seq(vec![
            join_forces(),
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::Search {
                    shuffle: true,
                    filter: ObjectFilter::basic_land_card_in_library(),
                    max: Amount::named(JOIN_FORCES),
                    together: vec![],
                    destination: CardDestination::BattlefieldTapped,
                }),
            },
        ]),
    )
}
