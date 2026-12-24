use crate::ids::JOVENS_FERRETS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Joven's Ferrets: Whenever this creature attacks, it gets +0/+2 until end of turn.
// At end of combat, tap all creatures that blocked this creature this turn. They don't untap during their controller's next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(JOVENS_FERRETS,"Joven's Ferrets","{G}",&["Ferret"],1,1)
.with_ability(Ability::triggered(Trigger::this_attacks(), vec![], Effect::pump_self(0, 2)).with_text("Whenever this creature attacks, it gets +0/+2 until end of turn."))
.with_ability(Ability::triggered(Trigger::step_begins(Step::EndOfCombat, Who::Any), vec![], Effect::seq(vec![Effect::call("blockers", Objects::Matching(ObjectFilter::creature().blocked_this_turn(ObjectFilter::attached_self()))), Effect::Tap(Objects::named("blockers")), Effect::doesnt_untap_during_next_untap_step(Objects::named("blockers"), None)])).with_text("At end of combat, tap all creatures that blocked this creature this turn. They don't untap during their controller's next untap step."))
}
