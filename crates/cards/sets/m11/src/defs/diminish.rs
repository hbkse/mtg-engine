use crate::ids::DIMINISH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Diminish: Target creature has base power and toughness 1/1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DIMINISH, "Diminish", "{U}").spell(
        vec![TargetSpec::creature()],
        Effect::until_end_of_turn(
            Objects::Target(0),
            ContinuousEffectKind::Characteristics(CharacteristicChanges {
                set_base_pt: Some((1, 1)),
                ..Default::default()
            }),
        ),
    )
}
