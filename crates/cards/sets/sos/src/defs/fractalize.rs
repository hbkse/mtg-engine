use crate::ids::FRACTALIZE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Fractalize: Until end of turn, target creature becomes a green and blue Fractal with base power and toughness each equal to X plus 1. (It loses all other colors and creature types.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(FRACTALIZE, "Fractalize", "{X}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Continuous {
                what: Objects::Target(0),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_colors: Some(vec![Color::Green, Color::Blue]),
                    set_subtypes: Some(vec!["Fractal".to_string()]),
                    ..Default::default()
                }),
                until_end_of_turn: true,
            },
            Effect::set_base_power_toughness(
                Objects::Target(0),
                Amount::Plus(Box::new(Amount::X), 1),
                Amount::Plus(Box::new(Amount::X), 1),
                true,
            ),
        ]),
    )
}
