use crate::helpers::*;
use crate::ids::EARTH_RUMBLE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Earth Rumble: Earthbend 2. When you do, up to one target creature you control fights target creature an opponent controls. (To earthbend 2, target land you control becomes a 0/0 creature with haste that's still a land. Put two +1/+1 counters on it. When it dies or is exiled, return it to the battlefield tapped. Creatures that fight each deal damage equal to their power to the other.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EARTH_RUMBLE, "Earth Rumble", "{3}{G}").spell(
        vec![land_you_control()],
        Effect::seq(vec![
            Effect::earthbend(0, 2),
            // Rule 603.12: a reflexive trigger, its targets chosen after
            // the earthbend (so the land creature may fight).
            Effect::ReflexiveTrigger {
                targets: vec![
                    TargetSpec::creature().you_control().optional(),
                    TargetSpec::creature().opponent_controls(),
                ],
                effect: Box::new(Effect::Fight {
                    a: Objects::Target(0),
                    b: Objects::Target(1),
                }),
            },
        ]),
    )
}
