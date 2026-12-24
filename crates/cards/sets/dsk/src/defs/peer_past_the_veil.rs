use crate::helpers::*;
use crate::ids::PEER_PAST_THE_VEIL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Peer Past the Veil: Discard your hand. Then draw X cards, where X is the number of card types among cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PEER_PAST_THE_VEIL, "Peer Past the Veil", "{2}{R}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Discard {
                player: PlayerRef::Controller,
                count: None,
            },
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: card_types_in_your_graveyard(),
            },
        ]),
    )
}
