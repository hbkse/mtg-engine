use crate::helpers::*;
use crate::ids::IM_A_DOCTOR_NOT_A;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// I'm a Doctor, Not a . . .: Put a +1/+1 counter on target creature you control. Untap it. Until end of turn, it gets +1/+1 and becomes a Doctor. (It loses all other creature types.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(IM_A_DOCTOR_NOT_A, "I'm a Doctor, Not a . . .", "{G}").spell(
        vec![TargetSpec::creature().you_control()],
        Effect::seq(vec![
            plus_counter(0),
            Effect::Untap(Objects::Target(0)),
            Effect::pump(0, 1, 1),
            // Rule 205.1a: "becomes a Doctor" replaces its creature types.
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_subtypes: Some(vec!["Doctor".into()]),
                    ..Default::default()
                }),
            ),
        ]),
    )
}
