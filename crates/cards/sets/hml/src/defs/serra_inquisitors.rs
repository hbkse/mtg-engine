use crate::ids::SERRA_INQUISITORS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Serra Inquisitors: Whenever this creature blocks or becomes blocked by one or more black creatures, this creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SERRA_INQUISITORS,"Serra Inquisitors","{4}{W}",&["Human","Cleric"],3,3)
.with_ability(Ability::triggered(Trigger::AnyOf(vec![Trigger::Blocks { what: ObjectFilter::attached_self(), each_creature: false, blocked: Some(ObjectFilter::creature().color(Color::Black)) }, Trigger::BecomesBlocked { what: ObjectFilter::attached_self(), each_creature: false, by: Some(ObjectFilter::creature().color(Color::Black)) }]), vec![], Effect::pump_self(2, 0)).with_text("Whenever this creature blocks or becomes blocked by one or more black creatures, this creature gets +2/+0 until end of turn."))
}
