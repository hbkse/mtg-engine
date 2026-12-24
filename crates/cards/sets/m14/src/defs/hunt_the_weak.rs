use crate::helpers::*;
use crate::ids::HUNT_THE_WEAK;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Hunt the Weak: Put a +1/+1 counter on target creature you control. Then that creature fights target creature you don't control. (Each deals damage equal to its power to the other.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HUNT_THE_WEAK, "Hunt the Weak", "{3}{G}").spell(
        vec![
            TargetSpec::creature().you_control(),
            TargetSpec::object(opponents_creature()),
        ],
        Effect::seq(vec![
            plus_counter(0),
            // Rule 701.14a: fight.
            Effect::Fight {
                a: Objects::Target(0),
                b: Objects::Target(1),
            },
        ]),
    )
}
