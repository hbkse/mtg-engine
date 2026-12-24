use crate::helpers::*;
use crate::ids::COLLECTIVE_UNCONSCIOUS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Collective Unconscious: Draw a card for each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        COLLECTIVE_UNCONSCIOUS,
        "Collective Unconscious",
        "{4}{G}{G}",
    )
    .spell(
        vec![],
        Effect::DrawCards {
            player: PlayerRef::Controller,
            count: count(creatures_you_control()),
        },
    )
}
