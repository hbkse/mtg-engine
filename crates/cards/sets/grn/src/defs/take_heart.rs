use crate::helpers::*;
use crate::ids::TAKE_HEART;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Take Heart: Target creature gets +2/+2 until end of turn. You gain 1 life for each attacking creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TAKE_HEART, "Take Heart", "{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 2, 2),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: count(creatures_you_control().attacking()),
            },
        ]),
    )
}
