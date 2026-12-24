use crate::ids::FINAL_FORTUNE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::state::DelayedAt;

// Final Fortune: Take an extra turn after this one. At the beginning of that turn's end step, you lose the game.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FINAL_FORTUNE, "Final Fortune", "{R}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ExtraTurn {
                player: PlayerRef::Controller,
                rules: vec![],
            },
            // Rules 500.7 / 603.7a: tied to that extra turn, whatever other
            // turns come first.
            Effect::Delayed {
                at: DelayedAt::EndStepOfExtraTurn(None),
                effect: Box::new(Effect::LoseGame {
                    player: PlayerRef::Controller,
                }),
                targets: vec![],
                this_turn: false,
            },
        ]),
    )
}
