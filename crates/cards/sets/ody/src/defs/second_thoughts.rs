use crate::ids::SECOND_THOUGHTS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Second Thoughts: Exile target attacking creature.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SECOND_THOUGHTS, "Second Thoughts", "{4}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().attacking())],
        Effect::seq(vec![Effect::exile(Objects::Target(0)), Effect::draw(1)]),
    )
}
