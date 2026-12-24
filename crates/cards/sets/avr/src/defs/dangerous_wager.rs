use crate::ids::DANGEROUS_WAGER;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Dangerous Wager: Discard your hand, then draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DANGEROUS_WAGER, "Dangerous Wager", "{1}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Discard {
                player: PlayerRef::Controller,
                count: None,
            },
            Effect::draw(2),
        ]),
    )
}
