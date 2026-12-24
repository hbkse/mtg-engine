use crate::helpers::*;
use crate::ids::COSMIC_EPIPHANY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Cosmic Epiphany: Draw cards equal to the number of instant and sorcery cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(COSMIC_EPIPHANY, "Cosmic Epiphany", "{4}{U}{U}").spell(
        vec![],
        Effect::DrawCards {
            player: PlayerRef::Controller,
            count: count(instant_or_sorcery_in_your_graveyard()),
        },
    )
}
