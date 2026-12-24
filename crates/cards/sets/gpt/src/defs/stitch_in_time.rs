use crate::ids::STITCH_IN_TIME;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Stitch in Time: Flip a coin. If you win the flip, take an extra turn after this one.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STITCH_IN_TIME, "Stitch in Time", "{1}{U}{R}").spell(
        vec![],
        Effect::flip_coin(
            Some(Effect::ExtraTurn {
                player: PlayerRef::Controller,
                rules: vec![],
            }),
            None,
        ),
    )
}
