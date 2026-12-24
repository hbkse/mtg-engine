use crate::ids::GRIP_OF_CHAOS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;

// Grip of Chaos: Whenever a spell or ability is put onto the stack, if it has a single target, reselect its target at random. (Select from among all legal targets.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GRIP_OF_CHAOS, "Grip of Chaos", "{4}{R}{R}").with_ability(
        Ability::triggered(
            Trigger::On(EventFilter::new(EventKind::PutOnStackWithOneTarget)),
            vec![],
            Effect::reselect_target_at_random(Objects::Triggering),
        )
        .with_text("Whenever a spell or ability is put onto the stack, if it has a single target, reselect its target at random."),
    )
}
