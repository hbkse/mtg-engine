use crate::ids::THOUGHT_COLLAPSE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Thought Collapse: Counter target spell. Its controller mills three cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(THOUGHT_COLLAPSE, "Thought Collapse", "{1}{U}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![
            Effect::counter(0),
            Effect::Mill {
                player: PlayerRef::ControllerOfTarget(0),
                count: Amount::Fixed(3),
            },
        ]),
    )
}
