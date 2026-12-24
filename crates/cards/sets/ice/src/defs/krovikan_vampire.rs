use crate::ids::KROVIKAN_VAMPIRE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{EventRole, ObjectFilter};
use mtg_engine_core::turn::Step;

// Krovikan Vampire: At the beginning of each end step, if a creature dealt damage by this creature this turn died, put that card onto the battlefield under your control. Sacrifice it when you lose control of this creature.
pub fn card() -> CardDefinition {
    let died = || EventFilter::dies(ObjectFilter::creature().damaged_by_source());
    CardDefinition::creature(KROVIKAN_VAMPIRE,"Krovikan Vampire","{3}{B}{B}",&["Vampire"],3,3)
.with_ability(
// Rule 603.4: an intervening "if" clause.
Ability::triggered_if(Trigger::step_begins(Step::End, Who::Any), Condition::Happened { event: died(), window: Window::ThisTurn }, vec![], Effect::seq(vec![Effect::PutOntoBattlefield { what: Objects::Matching(ObjectFilter::card_in_graveyard().events_this_turn(died(), EventRole::Object)), owner_controls: false, under: Some(PlayerRef::Controller), attached_to: None, tapped: false, counters: vec![] }.named("entered"), Effect::delayed(DelayedAt::LoseControlOfSource, Effect::sacrifice(Objects::named("entered")))])).with_text("At the beginning of each end step, if a creature dealt damage by this creature this turn died, put that card onto the battlefield under your control. Sacrifice it when you lose control of this creature."))
}
