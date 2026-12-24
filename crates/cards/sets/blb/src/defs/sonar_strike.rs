use crate::helpers::*;
use crate::ids::SONAR_STRIKE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sonar Strike: Sonar Strike deals 4 damage to target attacking, blocking, or tapped creature. You gain 3 life if you control a Bat.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SONAR_STRIKE, "Sonar Strike", "{1}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().any_of(vec![
            ObjectFilter::creature().in_combat(),
            ObjectFilter::creature().tapped(true),
        ]))],
        Effect::seq(vec![
            Effect::damage(4, 0),
            Effect::when(
                you_control_one(ObjectFilter::permanent().subtype("Bat").you_control()),
                Effect::gain_life(3),
            ),
        ]),
    )
}
