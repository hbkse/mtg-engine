use crate::helpers::*;
use crate::ids::SAVAGE_PUNCH;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Savage Punch: Target creature you control fights target creature you don't control.
// Ferocious — The creature you control gets +2/+2 until end of turn before it fights if you control a creature with power 4 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SAVAGE_PUNCH, "Savage Punch", "{1}{G}").spell(
        vec![
            TargetSpec::creature().you_control(),
            TargetSpec::object(opponents_creature()),
        ],
        Effect::seq(vec![
            Effect::when(ferocious(), Effect::pump(0, 2, 2)),
            Effect::Fight {
                a: Objects::Target(0),
                b: Objects::Target(1),
            },
        ]),
    )
}
