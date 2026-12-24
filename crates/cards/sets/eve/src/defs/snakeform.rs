use crate::ids::SNAKEFORM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Snakeform: Until end of turn, target creature loses all abilities and becomes a green Snake with base power and toughness 1/1.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SNAKEFORM, "Snakeform", "{2}{G/U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            // Rules 613.1: the changes apply in layers; abilities it gains
            // after this resolves are kept (611.2c).
            Effect::Continuous {
                what: Objects::Target(0),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    lose_all_abilities: true,
                    set_colors: Some(vec![Color::Green]),
                    set_subtypes: Some(vec!["Snake".to_string()]),
                    set_base_pt: Some((1, 1)),
                    ..Default::default()
                }),
                until_end_of_turn: true,
            },
            Effect::draw(1),
        ]),
    )
}
