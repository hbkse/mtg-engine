use crate::ids::RAY_OF_COMMAND;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::TargetSpec;

// Ray of Command: Untap target creature an opponent controls and gain control of it until end of turn. That creature gains haste until end of turn. When you lose control of the creature, tap it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RAY_OF_COMMAND, "Ray of Command", "{3}{U}").spell(
        vec![TargetSpec::creature().opponent_controls()],
        Effect::seq(vec![
            Effect::Untap(Objects::Target(0)),
            Effect::GainControl {
                what: Objects::Target(0),
                player: mtg_engine_core::effect::PlayerRef::Controller,
                until_end_of_turn: true,
            },
            Effect::gain_keyword(Objects::Target(0), mtg_engine_core::ability::Keyword::Haste),
            // Rule 603.10d: a delayed trigger that looks back.
            Effect::Delayed {
                at: DelayedAt::LoseControl { target: 0 },
                effect: Box::new(Effect::Tap(Objects::Target(0))),
                targets: vec![],
                this_turn: false,
            },
        ]),
    )
}
