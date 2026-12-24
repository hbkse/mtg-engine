use crate::ids::MULTIPLY_BY_ZERO;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Multiply by Zero: Target creature has base power and toughness 0/0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MULTIPLY_BY_ZERO, "Multiply by Zero", "{1}{B}").spell(
        vec![TargetSpec::creature()],
        // Rule 613.4b: layer 7b.
        Effect::until_end_of_turn(
            Objects::Target(0),
            ContinuousEffectKind::Characteristics(CharacteristicChanges {
                set_base_pt: Some((0, 0)),
                ..Default::default()
            }),
        ),
    )
}
