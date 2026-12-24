use crate::ids::ARGENT_MUTATION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Argent Mutation: Target permanent becomes an artifact in addition to its other types until end of turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ARGENT_MUTATION, "Argent Mutation", "{2}{U}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent())],
        Effect::seq(vec![
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Artifact],
                    ..Default::default()
                }),
            ),
            Effect::draw(1),
        ]),
    )
}
