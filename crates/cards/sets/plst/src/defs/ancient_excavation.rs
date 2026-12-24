use crate::helpers::*;
use crate::ids::ANCIENT_EXCAVATION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Ancient Excavation: Draw cards equal to the number of cards in your hand, then discard a card for each card drawn this way.
// Basic landcycling {2} ({2}, Discard this card: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(ANCIENT_EXCAVATION, "Ancient Excavation", "{2}{U}{B}")
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: cards_in_your_hand(),
                }
                .named("drawn"),
                Effect::Discard {
                    player: PlayerRef::Controller,
                    count: Some(Amount::named("drawn")),
                },
            ]),
        )
        .with_ability(Ability::typecycling("Basic land", "{2}"))
}
