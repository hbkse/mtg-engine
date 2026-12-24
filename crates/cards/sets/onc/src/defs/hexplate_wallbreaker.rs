use crate::helpers::*;
use crate::ids::HEXPLATE_WALLBREAKER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Hexplate Wallbreaker: For Mirrodin! (When this Equipment enters, create a 2/2 red Rebel creature token, then attach this to it.)
// Equipped creature gets +2/+2.
// Whenever equipped creature attacks, if it's the first combat phase of the turn, untap each attacking creature. After this phase, there is an additional combat phase.
// Equip {3}{R}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(HEXPLATE_WALLBREAKER, "Hexplate Wallbreaker", "{3}{R}{R}", "{3}{R}")
.with_ability(for_mirrodin())
.with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
.with_ability(Ability::triggered_if(
    Trigger::attacks(ObjectFilter::attached()),
    Condition::AmountEquals {
        amount: Amount::count_this_turn(
            EventFilter::new(EventKind::StepBegan).with(EventPredicate::Step(Step::BeginningOfCombat)),
        ),
        n: 1,
    },
    vec![],
    Effect::seq(vec![
        Effect::Untap(Objects::Matching(ObjectFilter::creature().attacking())),
        Effect::additional_combat_phase(),
    ]),
).with_text("Whenever equipped creature attacks, if it's the first combat phase of the turn, untap each attacking creature. After this phase, there is an additional combat phase."))
}
