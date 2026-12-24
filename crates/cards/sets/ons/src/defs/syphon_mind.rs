use crate::helpers::*;
use crate::ids::SYPHON_MIND;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Syphon Mind: Each other player discards a card. You draw a card for each card discarded this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SYPHON_MIND, "Syphon Mind", "{3}{B}").spell(
        vec![],
        Effect::seq(vec![
            discard_for(1, PlayerRef::EachOpponent).named("discarded"),
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::named("discarded"),
            },
        ]),
    )
}
