use crate::ids::INVERT_POLARITY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Invert Polarity: Choose target spell, then flip a coin. If you win the flip, gain control of that spell and you may choose new targets for it. If you lose the flip, counter that spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(INVERT_POLARITY, "Invert Polarity", "{U}{U}{R}").spell(
        vec![TargetSpec::spell()],
        Effect::flip_coin(
            // Rules 108.4 / 110.2b: control changes first, so the new
            // targets are chosen as its new controller.
            Some(Effect::seq(vec![
                Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: false,
                },
                Effect::ChangeAnyTargetsOfTarget {
                    target: Objects::Target(0),
                },
            ])),
            Some(Effect::counter(Objects::Target(0))),
        ),
    )
}
