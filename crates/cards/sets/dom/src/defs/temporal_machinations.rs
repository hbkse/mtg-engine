use crate::helpers::*;
use crate::ids::TEMPORAL_MACHINATIONS;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Temporal Machinations: Return target creature to its owner's hand. If you control an artifact, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TEMPORAL_MACHINATIONS, "Temporal Machinations", "{2}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::when(
                you_control_one(ObjectFilter::permanent().with_type(CardType::Artifact)),
                Effect::draw(1),
            ),
        ]),
    )
}
