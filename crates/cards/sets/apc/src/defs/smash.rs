use crate::ids::SMASH;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Smash: Destroy target artifact.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SMASH, "Smash", "{2}{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Artifact),
        )],
        Effect::seq(vec![Effect::Destroy(Objects::Target(0)), Effect::draw(1)]),
    )
}
