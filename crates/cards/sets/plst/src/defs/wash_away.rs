use crate::ids::WASH_AWAY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate, TargetSpec};

// Wash Away: Cleave {1}{U}{U} (You may cast this spell for its cleave cost. If you do, remove the words in square brackets.)
// Counter target spell [that wasn't cast from its owner's hand].
pub fn card() -> CardDefinition {
    CardDefinition::instant(WASH_AWAY, "Wash Away", "{U}")
        .spell(
            vec![TargetSpec::object(
                // Rule 601.2a: from any hand, its owner's, whoever cast it.
                ObjectFilter::spell().with(!Predicate::CastFrom(FilterZone::Hand)),
            )],
            Effect::counter(0),
        )
        .with_cleave(
            "{1}{U}{U}",
            vec![TargetSpec::object(ObjectFilter::spell())],
            Effect::counter(0),
        )
}
