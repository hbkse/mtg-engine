use crate::helpers::*;
use crate::ids::GRIM_FLOWERING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Grim Flowering: Draw a card for each creature card in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GRIM_FLOWERING, "Grim Flowering", "{5}{G}").spell(
        vec![],
        Effect::DrawCards {
            player: PlayerRef::Controller,
            count: count(creature_card_in_your_graveyard()),
        },
    )
}
