use crate::helpers::*;
use crate::ids::VOLATILE_CLAWS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Volatile Claws: Until end of turn, creatures you control get +2/+0 and gain all creature types.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VOLATILE_CLAWS, "Volatile Claws", "{2}{R}").spell(
        vec![],
        Effect::seq(vec![
            pump_team(2, 0),
            Effect::until_end_of_turn(
                Objects::Matching(creatures_you_control()),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    all_creature_types: true,
                    ..Default::default()
                }),
            ),
        ]),
    )
}
