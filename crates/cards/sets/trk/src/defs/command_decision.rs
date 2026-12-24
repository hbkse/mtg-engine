use crate::ids::COMMAND_DECISION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Command Decision: Choose one —
// • Destroy target creature with power 4 or greater.
// • Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(COMMAND_DECISION, "Command Decision", "{1}{W}").modal(vec![
        (
            vec![TargetSpec::object(ObjectFilter::creature().min_power(4))],
            Effect::Destroy(Objects::Target(0)),
        ),
        (vec![], Effect::draw(1)),
    ])
}
