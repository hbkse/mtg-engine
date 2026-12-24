use crate::helpers::*;
use crate::ids::SWIFT_KICK;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Swift Kick: Target creature you control gets +1/+0 until end of turn. It fights target creature you don't control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SWIFT_KICK, "Swift Kick", "{3}{R}").spell(
        vec![
            TargetSpec::creature().you_control(),
            TargetSpec::object(opponents_creature()),
        ],
        Effect::seq(vec![
            Effect::pump(0, 1, 0),
            Effect::Fight {
                a: Objects::Target(0),
                b: Objects::Target(1),
            },
        ]),
    )
}
