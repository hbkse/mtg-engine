use crate::helpers::card_types_in_your_graveyard;
use crate::ids::LUCID_DREAMS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Lucid Dreams: Draw X cards, where X is the number of card types among cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LUCID_DREAMS, "Lucid Dreams", "{3}{U}{U}").spell(
        vec![],
        Effect::DrawCards {
            player: PlayerRef::Controller,
            count: card_types_in_your_graveyard(),
        },
    )
}
