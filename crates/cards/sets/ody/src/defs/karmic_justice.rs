use crate::helpers::*;
use crate::ids::KARMIC_JUSTICE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Karmic Justice: Whenever a spell or ability an opponent controls destroys a noncreature permanent you control, you may destroy target permanent that opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(KARMIC_JUSTICE, "Karmic Justice", "{2}{W}")
    .with_ability(Ability::triggered(Trigger::On(EventFilter::new(EventKind::Destroyed).object(ObjectFilter::permanent().not_type(CardType::Creature).you_control()).with(EventPredicate::CauseControlledBy(Who::Opponent))), vec![TargetSpec::object(ObjectFilter::permanent().opponent_controls())], may(Effect::Destroy(Objects::Target(0)))).with_text("Whenever a spell or ability an opponent controls destroys a noncreature permanent you control, you may destroy target permanent that opponent controls."))
}
