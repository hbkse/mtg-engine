use crate::helpers::*;
use crate::ids::I_AM_IRON_MAN;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// I Am Iron Man: Until end of turn, target artifact or creature becomes an artifact creature with base power and toughness 4/4 and gains flying.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(I_AM_IRON_MAN, "I Am Iron Man", "{2}{U}").spell(
        vec![TargetSpec::object(artifact_or_creature())],
        Effect::seq(vec![
            // Rule 205.1b: "becomes an artifact creature" keeps its other
            // types.
            Effect::Continuous {
                what: Objects::Target(0),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![Artifact, Creature],
                    set_base_pt: Some((4, 4)),
                    add_abilities: vec![Ability::Keyword(Flying)],
                    ..Default::default()
                }),
                until_end_of_turn: true,
            },
            Effect::draw(1),
        ]),
    )
}
