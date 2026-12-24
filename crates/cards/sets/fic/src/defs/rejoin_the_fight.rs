use crate::helpers::*;
use crate::ids::REJOIN_THE_FIGHT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};

// Rejoin the Fight: Mill three cards. Then starting with the next opponent in turn order, each opponent chooses a creature card in your graveyard that hasn't been chosen. Return each card chosen this way to the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(REJOIN_THE_FIGHT, "Rejoin the Fight", "{5}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(3),
            },
            // Two players: the one opponent chooses, so nothing "has been
            // chosen" before.
            Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::choose_objects(
                    PlayerRef::ThatPlayer,
                    creature_card_in_your_graveyard(),
                    1,
                )),
            }
            .named("chosen"),
            Effect::PutOntoBattlefield {
                what: Objects::named("chosen"),
                owner_controls: false,
                under: Some(PlayerRef::Controller),
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        ]),
    )
}
