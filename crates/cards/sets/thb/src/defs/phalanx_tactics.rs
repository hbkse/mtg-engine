use crate::helpers::*;
use crate::ids::PHALANX_TACTICS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Phalanx Tactics: Target creature you control gets +2/+1 until end of turn. Each other creature you control gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PHALANX_TACTICS, "Phalanx Tactics", "{1}{W}").spell(
        vec![TargetSpec::creature().you_control()],
        Effect::seq(vec![
            Effect::pump(0, 2, 1),
            Effect::Pump {
                what: Objects::Matching(creatures_you_control().other_than_target(0)),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
        ]),
    )
}
