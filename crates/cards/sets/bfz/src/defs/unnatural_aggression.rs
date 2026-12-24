use crate::helpers::*;
use crate::ids::UNNATURAL_AGGRESSION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Unnatural Aggression: Devoid (This card has no color.)
// Target creature you control fights target creature an opponent controls. If the creature an opponent controls would die this turn, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(UNNATURAL_AGGRESSION, "Unnatural Aggression", "{2}{G}")
        .devoid()
        .spell(
            vec![
                TargetSpec::creature().you_control(),
                TargetSpec::object(opponents_creature()),
            ],
            Effect::seq(vec![
                Effect::Fight {
                    a: Objects::Target(0),
                    b: Objects::Target(1),
                },
                exile_instead_of_dying(1),
            ]),
        )
}
