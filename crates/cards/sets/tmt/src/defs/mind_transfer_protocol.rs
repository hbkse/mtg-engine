use crate::helpers::*;
use crate::ids::MIND_TRANSFER_PROTOCOL;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Mind Transfer Protocol: Until end of turn, target artifact or creature becomes an artifact creature with base power and toughness 4/5.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MIND_TRANSFER_PROTOCOL, "Mind Transfer Protocol", "{2}{U}").spell(
        vec![TargetSpec::object(artifact_or_creature())],
        Effect::seq(vec![
            // Rule 205.1b: it keeps its other types.
            Effect::Continuous {
                what: Objects::Target(0),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![Artifact, Creature],
                    set_base_pt: Some((4, 5)),
                    ..Default::default()
                }),
                until_end_of_turn: true,
            },
            Effect::draw(1),
        ]),
    )
}
