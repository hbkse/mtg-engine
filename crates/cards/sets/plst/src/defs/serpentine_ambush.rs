use crate::ids::SERPENTINE_AMBUSH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Serpentine Ambush: Until end of turn, target creature becomes a blue Serpent with base power and toughness 5/5.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SERPENTINE_AMBUSH, "Serpentine Ambush", "{1}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::Continuous {
            what: Objects::Target(0),
            kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                set_subtypes: Some(vec!["Serpent".to_string()]),
                set_colors: Some(vec![Color::Blue]),
                set_base_pt: Some((5, 5)),
                ..Default::default()
            }),
            until_end_of_turn: true,
        },
    )
}
