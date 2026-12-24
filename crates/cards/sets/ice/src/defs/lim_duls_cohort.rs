use crate::ids::LIM_DULS_COHORT;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Lim-Dûl's Cohort: Whenever this creature blocks or becomes blocked by a creature, that creature can't be regenerated this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LIM_DULS_COHORT,"Lim-Dûl's Cohort","{1}{B}{B}",&["Zombie"],2,3)
.with_ability(Ability::triggered(Trigger::AnyOf(vec![Trigger::Blocks { what: ObjectFilter::attached_self(), each_creature: true, blocked: None }, Trigger::BecomesBlocked { what: ObjectFilter::attached_self(), each_creature: true, by: None }]), vec![], Effect::restrict(Objects::Triggering, Restriction::CantBeRegenerated)).with_text("Whenever this creature blocks or becomes blocked by a creature, that creature can't be regenerated this turn."))
}
