use crate::ids::TOPPLE_THE_STATUE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Topple the Statue: Tap target permanent. If it's an artifact, destroy it.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TOPPLE_THE_STATUE, "Topple the Statue", "{2}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent())],
        Effect::seq(vec![
            Effect::Tap(Objects::Target(0)),
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::permanent().with_type(CardType::Artifact),
                },
                Effect::Destroy(Objects::Target(0)),
            ),
            Effect::draw(1),
        ]),
    )
}
