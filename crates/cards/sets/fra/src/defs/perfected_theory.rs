use crate::ids::PERFECTED_THEORY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Perfected Theory: Choose one — • Target creature has base power and toughness 1/1 until end of turn. • Target creature has base power and toughness 4/5 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PERFECTED_THEORY, "Perfected Theory", "{U}").modal(vec![
        (vec![TargetSpec::creature()], set_base_pt(0, 1, 1)),
        (vec![TargetSpec::creature()], set_base_pt(0, 4, 5)),
    ])
}

fn set_base_pt(target: usize, power: i32, toughness: i32) -> Effect {
    Effect::until_end_of_turn(
        Objects::Target(target),
        ContinuousEffectKind::Characteristics(CharacteristicChanges {
            set_base_pt: Some((power, toughness)),
            ..Default::default()
        }),
    )
}
