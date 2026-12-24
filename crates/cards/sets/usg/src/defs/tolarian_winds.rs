use crate::ids::TOLARIAN_WINDS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Tolarian Winds: Discard all the cards in your hand, then draw that many cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TOLARIAN_WINDS, "Tolarian Winds", "{1}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Discard {
                player: PlayerRef::Controller,
                count: None,
            }
            .named("discarded"),
            // "That many": the number discarded (rule 608.2c).
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::named("discarded"),
            },
        ]),
    )
}
