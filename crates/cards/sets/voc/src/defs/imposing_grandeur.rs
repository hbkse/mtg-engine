use crate::helpers::*;
use crate::ids::IMPOSING_GRANDEUR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};

// Imposing Grandeur: Each player may discard their hand and draw cards equal to the greatest mana value of a commander they own on the battlefield or in the command zone.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(IMPOSING_GRANDEUR, "Imposing Grandeur", "{4}{R}").spell(
        vec![],
        // Rules 101.4 / 608.2e: each player decides in turn order, then
        // those who do discard at once, then they draw.
        Effect::EachPlayerMay {
            players: PlayerRef::EachPlayer,
            effect: Box::new(Effect::seq(vec![
                Effect::Discard {
                    player: PlayerRef::EachWhoDoes,
                    count: None,
                },
                Effect::ForEachPlayer {
                    players: PlayerRef::EachWhoDoes,
                    effect: Box::new(Effect::DrawCards {
                        player: PlayerRef::ThatPlayer,
                        count: Amount::Aggregate {
                            over: Objects::Matching(
                                ObjectFilter::commander_in_play_or_command_zone(
                                    ControllerFilter::ThatPlayer,
                                ),
                            ),
                            what: Aggregate::GreatestManaValue,
                        },
                    }),
                },
            ])),
        },
    )
}
