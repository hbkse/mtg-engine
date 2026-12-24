use crate::helpers::*;
use crate::ids::RELICS_ROAR;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Relic's Roar: Until end of turn, target artifact or creature becomes a Dinosaur artifact creature with base power and toughness 4/3 in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RELICS_ROAR, "Relic's Roar", "{U}").spell(
        vec![TargetSpec::object(artifact_or_creature())],
        Effect::Continuous {
            what: Objects::Target(0),
            kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                add_types: vec![CardType::Artifact, CardType::Creature],
                add_subtypes: strings(&["Dinosaur"]),
                set_base_pt: Some((4, 3)),
                ..Default::default()
            }),
            until_end_of_turn: true,
        },
    )
}
