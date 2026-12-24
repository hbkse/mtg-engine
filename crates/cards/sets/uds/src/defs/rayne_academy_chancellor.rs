use crate::helpers::*;
use crate::ids::RAYNE_ACADEMY_CHANCELLOR;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Rayne, Academy Chancellor: Whenever you or a permanent you control becomes the target of a spell or ability an opponent controls, you may draw a card. You may draw an additional card if Rayne is enchanted.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RAYNE_ACADEMY_CHANCELLOR, "Rayne, Academy Chancellor", "{2}{U}", &["Human", "Wizard"], 1, 1).legendary()
.with_ability(Ability::triggered(Trigger::AnyOf(vec![Trigger::targeted(ObjectFilter::permanent().you_control(), Who::Opponent), Trigger::On(EventFilter::new(EventKind::Targeted).with(EventPredicate::TargetPlayer(Who::You)).by(Who::Opponent))]), vec![], Effect::seq(vec![Effect::Optional { effect: Box::new(Effect::draw(1)) }, Effect::when(this_is_enchanted(), Effect::Optional { effect: Box::new(Effect::draw(1)) })])).with_text("Whenever you or a permanent you control becomes the target of a spell or ability an opponent controls, you may draw a card. You may draw an additional card if Rayne is enchanted."))
}
